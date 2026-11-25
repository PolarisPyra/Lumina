=== FUN_1400ca3c0 1400ca3c0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400ca3c0(longlong param_1,longlong *param_2)

{
  longlong *plVar1;
  int *piVar2;
  longlong lVar3;
  longlong *plVar4;
  longlong *plVar5;
  int iVar6;
  longlong lVar7;
  undefined1 auStack_78 [32];
  undefined4 local_58;
  undefined4 uStack_54;
  undefined4 uStack_50;
  undefined4 uStack_4c;
  undefined8 local_48;
  undefined8 uStack_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_78;
  local_48 = 0;
  uStack_40 = (longlong *)0x0;
  FUN_1400ad070(param_1 + 0x218,&local_48,*(undefined4 *)(*param_2 + 0x20));
  lVar7 = local_48;
  FUN_1400eff70(local_48,param_2);
  lVar3 = *param_2;
  *(int *)(lVar3 + 0x38) = (0x10 - *(int *)(lVar3 + 0x3c)) - *(int *)(lVar3 + 0x38);
  iVar6 = *(int *)(lVar3 + 0x2c);
  switch(iVar6) {
  case 5:
  case 7:
  case 9:
  case 0xb:
    iVar6 = iVar6 + 1;
    break;
  case 6:
  case 8:
  case 10:
  case 0xc:
    iVar6 = iVar6 + -1;
    break;
  default:
    goto switchD_1400ca448_default;
  }
  *(int *)(lVar3 + 0x2c) = iVar6;
switchD_1400ca448_default:
  FUN_1400f00e0(lVar7,param_2);
  plVar5 = uStack_40;
  lVar3 = *(longlong *)(param_1 + 400);
  if (uStack_40 != (longlong *)0x0) {
    LOCK();
    *(int *)(uStack_40 + 1) = (int)uStack_40[1] + 1;
    UNLOCK();
  }
  local_58 = (undefined4)local_48;
  uStack_54 = local_48._4_4_;
  uStack_50 = (undefined4)uStack_40;
  uStack_4c = uStack_40._4_4_;
  if (((lVar7 != 0) && (0 < *(int *)(lVar3 + 0x10))) && (*(char *)(lVar7 + 8) == '\0')) {
    *(undefined1 *)(lVar7 + 8) = 1;
    plVar4 = *(longlong **)(lVar3 + 0x30);
    if (plVar4 == *(longlong **)(lVar3 + 0x38)) {
      FUN_140020c00(lVar3 + 0x28,plVar4,&local_58);
    }
    else {
      *plVar4 = 0;
      plVar4[1] = 0;
      if (uStack_40 != (longlong *)0x0) {
        LOCK();
        *(int *)(uStack_40 + 1) = (int)uStack_40[1] + 1;
        UNLOCK();
      }
      *plVar4 = lVar7;
      plVar4[1] = (longlong)uStack_40;
      *(longlong *)(lVar3 + 0x30) = *(longlong *)(lVar3 + 0x30) + 0x10;
    }
  }
  plVar4 = (longlong *)CONCAT44(uStack_4c,uStack_50);
  if (plVar4 != (longlong *)0x0) {
    LOCK();
    plVar1 = plVar4 + 1;
    lVar3 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar3 == 1) {
      (**(code **)*plVar4)(plVar4);
      LOCK();
      piVar2 = (int *)((longlong)plVar4 + 0xc);
      iVar6 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar6 == 1) {
        (**(code **)(*plVar4 + 8))(plVar4);
      }
    }
  }
  lVar3 = *(longlong *)(*param_2 + 0x60);
  for (lVar7 = *(longlong *)(*param_2 + 0x58); lVar7 != lVar3; lVar7 = lVar7 + 0x10) {
    FUN_1400ca3c0(param_1,lVar7);
  }
  if (plVar5 != (longlong *)0x0) {
    LOCK();
    plVar4 = plVar5 + 1;
    lVar3 = *plVar4;
    *(int *)plVar4 = (int)*plVar4 + -1;
    UNLOCK();
    if ((int)lVar3 == 1) {
      (**(code **)*plVar5)(plVar5);
      LOCK();
      piVar2 = (int *)((longlong)plVar5 + 0xc);
      iVar6 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar6 == 1) {
        (**(code **)(*plVar5 + 8))(plVar5);
      }
    }
  }
  return;
}


=== FUN_140010320 140010320

float * FUN_140010320(undefined8 param_1,float *param_2,longlong *param_3)

{
  longlong lVar1;
  bool bVar2;
  float fVar3;
  float fVar4;
  longlong lVar5;
  float fVar6;
  float fVar7;
  float fVar8;
  float fVar9;
  float local_58;
  float local_54;
  float local_50;
  float local_4c;
  
  lVar5 = *param_3;
  lVar1 = param_3[1];
  if (lVar5 == lVar1) {
    param_2[0] = 0.0;
    param_2[1] = 0.0;
    param_2[2] = 0.0;
    param_2[3] = 0.0;
  }
  else {
    fVar3 = NAN;
    fVar4 = -0.0;
    fVar7 = DAT_1403985d0;
    fVar8 = DAT_140398804;
    do {
      FUN_14000fe20(param_1,&local_58,lVar5);
      fVar6 = fVar7;
      fVar9 = fVar8;
      if ((((local_54 != 0.0) || (local_4c != 0.0)) || (local_58 != 0.0)) || (local_50 != 0.0)) {
        if (local_58 != local_50) {
          fVar6 = local_50;
          if (local_50 <= fVar7) {
            fVar6 = fVar7;
          }
          fVar9 = local_58;
          if (fVar8 <= local_58) {
            fVar9 = fVar8;
          }
        }
        if ((int)local_54 < (int)fVar3) {
          fVar3 = local_54;
        }
        if ((int)fVar4 < (int)local_4c) {
          fVar4 = local_4c;
        }
      }
      lVar5 = lVar5 + 0x10;
      fVar7 = fVar6;
      fVar8 = fVar9;
    } while (lVar5 != lVar1);
    if (fVar9 == DAT_140398804) {
      fVar9 = 0.0;
    }
    bVar2 = fVar6 != DAT_140398804;
    param_2[1] = fVar3;
    *param_2 = fVar9;
    fVar7 = 0.0;
    if (bVar2) {
      fVar7 = fVar6;
    }
    param_2[2] = fVar7;
    param_2[3] = fVar4;
  }
  return param_2;
}


=== FUN_1400ca880 1400ca880

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400ca880(longlong param_1,longlong *param_2,int param_3,int param_4)

{
  int *piVar1;
  int iVar2;
  uint uVar3;
  bool bVar4;
  bool bVar5;
  bool bVar6;
  bool bVar7;
  bool bVar8;
  bool bVar9;
  longlong *plVar10;
  int iVar11;
  longlong lVar12;
  longlong *plVar13;
  undefined8 *puVar14;
  longlong lVar15;
  longlong *plVar16;
  longlong *plVar17;
  longlong *plVar18;
  longlong *plVar19;
  longlong *plVar20;
  bool bVar21;
  undefined1 auStack_e8 [32];
  longlong *local_c8;
  longlong *local_c0;
  int local_b8;
  int local_b4;
  longlong *local_b0;
  longlong local_a8;
  longlong *local_a0;
  undefined8 local_98;
  longlong *local_90;
  undefined8 local_88;
  longlong *local_80;
  longlong local_78;
  longlong *plStack_70;
  longlong local_68;
  longlong *plStack_60;
  ulonglong local_58;
  
  local_58 = DAT_1403f19c0 ^ (ulonglong)auStack_e8;
  bVar9 = false;
  bVar8 = false;
  bVar7 = false;
  bVar6 = false;
  bVar5 = false;
  bVar4 = false;
  if (param_3 == param_4) {
    return 0;
  }
  local_c8 = (longlong *)*param_2;
  local_a0 = (longlong *)param_2[1];
  local_c0 = param_2;
  local_b8 = param_4;
  local_b4 = param_3;
  local_a8 = param_1;
  if (local_c8 == local_a0) {
LAB_1400cad97:
    FUN_140048f50(*(undefined8 *)(local_a8 + 0x180),local_c0);
    return 1;
  }
  plVar19 = param_2;
  plVar20 = param_2;
LAB_1400ca900:
  lVar12 = *local_c8;
  local_78 = 0;
  plStack_70 = (longlong *)0x0;
  lVar15 = *(longlong *)(lVar12 + 0x78);
  if (lVar15 != 0) {
    iVar11 = *(int *)(lVar15 + 8);
    do {
      if (iVar11 == 0) goto LAB_1400ca933;
      LOCK();
      iVar2 = *(int *)(lVar15 + 8);
      bVar21 = iVar11 == iVar2;
      if (bVar21) {
        *(int *)(lVar15 + 8) = iVar11 + 1;
      }
      else {
        iVar11 = iVar2;
      }
      UNLOCK();
    } while (!bVar21);
    local_78 = *(longlong *)(lVar12 + 0x70);
    plStack_70 = *(longlong **)(lVar12 + 0x78);
  }
LAB_1400ca933:
  plVar10 = plStack_70;
  if (local_78 != 0) goto LAB_1400caa67;
  plVar17 = *(longlong **)(*local_c8 + 0x60);
  plVar13 = *(longlong **)(*local_c8 + 0x58);
  if (plVar13 == plVar17) goto LAB_1400caa4d;
  plVar16 = plVar13;
  do {
    if (*(int *)(*plVar16 + 0x24) == 7) goto LAB_1400ca983;
    plVar16 = plVar16 + 2;
  } while (plVar16 != plVar17);
  bVar21 = false;
  goto LAB_1400caa69;
  while (plVar13 = plVar13 + 2, plVar13 != plVar17) {
LAB_1400ca983:
    if (*(int *)(*plVar13 + 0x24) == 7) {
      if (plVar13[1] != 0) {
        LOCK();
        piVar1 = (int *)(plVar13[1] + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      param_2 = (longlong *)plVar13[1];
      lVar12 = *plVar13;
      goto LAB_1400ca9b0;
    }
  }
  param_2 = (longlong *)0x0;
  lVar12 = 0;
LAB_1400ca9b0:
  bVar5 = true;
  plVar17 = *(longlong **)(lVar12 + 0x60);
  plVar13 = *(longlong **)(lVar12 + 0x58);
  if (plVar13 == plVar17) {
LAB_1400ca9e1:
    for (plVar17 = *(longlong **)(*local_c8 + 0x58); plVar17 != *(longlong **)(*local_c8 + 0x60);
        plVar17 = plVar17 + 2) {
      if (*(int *)(*plVar17 + 0x24) == 7) {
        if (plVar17[1] != 0) {
          LOCK();
          piVar1 = (int *)(plVar17[1] + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        plVar20 = (longlong *)plVar17[1];
        lVar12 = *plVar17;
        goto LAB_1400caa08;
      }
    }
    plVar20 = (longlong *)0x0;
    lVar12 = 0;
LAB_1400caa08:
    bVar5 = true;
    bVar4 = true;
    plVar17 = *(longlong **)(lVar12 + 0x60);
    plVar13 = *(longlong **)(lVar12 + 0x58);
    if (plVar13 != plVar17) {
      do {
        if ((*(int *)(*plVar13 + 0x24) == 9) && (*(int *)(*plVar13 + 0x28) == 1)) break;
        plVar13 = plVar13 + 2;
      } while (plVar13 != plVar17);
      if (plVar13 != plVar17) goto LAB_1400caa67;
    }
    if ((*(uint *)(*local_c8 + 0x24) < 0xd) &&
       ((0x1760U >> (*(uint *)(*local_c8 + 0x24) & 0x1f) & 1) != 0)) goto LAB_1400caa67;
LAB_1400caa4d:
    bVar21 = false;
  }
  else {
    do {
      if ((*(int *)(*plVar13 + 0x24) == 8) && (*(int *)(*plVar13 + 0x28) == 1)) break;
      plVar13 = plVar13 + 2;
    } while (plVar13 != plVar17);
    if (plVar13 == plVar17) goto LAB_1400ca9e1;
LAB_1400caa67:
    bVar21 = true;
  }
LAB_1400caa69:
  if ((bVar4) && (bVar4 = false, plVar20 != (longlong *)0x0)) {
    LOCK();
    plVar17 = plVar20 + 1;
    lVar12 = *plVar17;
    *(int *)plVar17 = (int)*plVar17 + -1;
    UNLOCK();
    if ((int)lVar12 == 1) {
      (**(code **)*plVar20)(plVar20);
      LOCK();
      piVar1 = (int *)((longlong)plVar20 + 0xc);
      iVar11 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar11 == 1) {
        (**(code **)(*plVar20 + 8))(plVar20);
      }
    }
  }
  if ((bVar5) && (bVar5 = false, param_2 != (longlong *)0x0)) {
    LOCK();
    plVar17 = param_2 + 1;
    lVar12 = *plVar17;
    *(int *)plVar17 = (int)*plVar17 + -1;
    UNLOCK();
    if ((int)lVar12 == 1) {
      (**(code **)*param_2)(param_2);
      LOCK();
      piVar1 = (int *)((longlong)param_2 + 0xc);
      iVar11 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar11 == 1) {
        (**(code **)(*param_2 + 8))(param_2);
      }
    }
  }
  if (bVar21) {
    if (plVar10 != (longlong *)0x0) {
      LOCK();
      plVar17 = plVar10 + 1;
      lVar12 = *plVar17;
      *(int *)plVar17 = (int)*plVar17 + -1;
      UNLOCK();
      if ((int)lVar12 == 1) {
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
    goto LAB_1400cad79;
  }
  uVar3 = *(uint *)(*local_c8 + 0x24);
  if ((uVar3 < 0xd) && ((0x1760U >> (uVar3 & 0x1f) & 1) != 0)) {
    lVar12 = *(longlong *)(*local_c8 + 0x60);
    if (*(longlong *)(lVar12 + -8) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(lVar12 + -8) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_80 = *(longlong **)(lVar12 + -8);
    puVar14 = &local_88;
    bVar7 = true;
    lVar12 = *(longlong *)(lVar12 + -0x10);
  }
  else {
    local_90 = (longlong *)0x0;
    puVar14 = &local_98;
    bVar6 = true;
    lVar12 = 0;
  }
  plVar17 = (longlong *)puVar14[1];
  *puVar14 = 0;
  puVar14[1] = 0;
  plVar13 = local_90;
  local_68 = lVar12;
  plStack_60 = plVar17;
  if ((bVar6) && (bVar6 = false, local_90 != (longlong *)0x0)) {
    LOCK();
    plVar16 = local_90 + 1;
    lVar15 = *plVar16;
    *(int *)plVar16 = (int)*plVar16 + -1;
    UNLOCK();
    if ((int)lVar15 == 1) {
      (**(code **)*local_90)(local_90);
      LOCK();
      piVar1 = (int *)((longlong)plVar13 + 0xc);
      iVar11 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar11 == 1) {
        (**(code **)(*plVar13 + 8))(plVar13);
      }
    }
  }
  plVar13 = local_80;
  if ((bVar7) && (bVar7 = false, local_80 != (longlong *)0x0)) {
    LOCK();
    plVar16 = local_80 + 1;
    lVar15 = *plVar16;
    *(int *)plVar16 = (int)*plVar16 + -1;
    UNLOCK();
    if ((int)lVar15 == 1) {
      (**(code **)*local_80)(local_80);
      LOCK();
      piVar1 = (int *)((longlong)plVar13 + 0xc);
      iVar11 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar11 == 1) {
        (**(code **)(*plVar13 + 8))(plVar13);
      }
    }
  }
  if (lVar12 != 0) {
    plVar13 = *(longlong **)(lVar12 + 0x60);
    plVar16 = *(longlong **)(lVar12 + 0x58);
    if (plVar16 != plVar13) {
      plVar18 = plVar16;
      do {
        if (*(int *)(*plVar18 + 0x24) == 7) goto LAB_1400cadd0;
        plVar18 = plVar18 + 2;
      } while (plVar18 != plVar13);
    }
  }
LAB_1400cac66:
  bVar21 = false;
  goto LAB_1400cac68;
  while (plVar16 = plVar16 + 2, plVar16 != plVar13) {
LAB_1400cadd0:
    if (*(int *)(*plVar16 + 0x24) == 7) {
      if (plVar16[1] != 0) {
        LOCK();
        piVar1 = (int *)(plVar16[1] + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      local_b0 = (longlong *)plVar16[1];
      lVar15 = *plVar16;
      goto LAB_1400cae04;
    }
  }
  lVar15 = 0;
  local_b0 = (longlong *)0x0;
LAB_1400cae04:
  plVar13 = *(longlong **)(lVar15 + 0x60);
  plVar16 = *(longlong **)(lVar15 + 0x58);
  if (plVar16 == plVar13) {
LAB_1400cae31:
    for (plVar13 = *(longlong **)(lVar12 + 0x58); plVar13 != *(longlong **)(lVar12 + 0x60);
        plVar13 = plVar13 + 2) {
      if (*(int *)(*plVar13 + 0x24) == 7) {
        if (plVar13[1] != 0) {
          LOCK();
          piVar1 = (int *)(plVar13[1] + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        plVar19 = (longlong *)plVar13[1];
        lVar15 = *plVar13;
        goto LAB_1400cae57;
      }
    }
    plVar19 = (longlong *)0x0;
    lVar15 = 0;
LAB_1400cae57:
    bVar9 = true;
    bVar8 = true;
    plVar13 = *(longlong **)(lVar15 + 0x60);
    plVar16 = *(longlong **)(lVar15 + 0x58);
    if (plVar16 != plVar13) {
      do {
        if ((*(int *)(*plVar16 + 0x24) == 9) && (*(int *)(*plVar16 + 0x28) == 1)) break;
        plVar16 = plVar16 + 2;
      } while (plVar16 != plVar13);
      if (plVar16 != plVar13) goto LAB_1400cae9e;
    }
    if ((0xc < *(uint *)(lVar12 + 0x24)) ||
       ((0x1760U >> (*(uint *)(lVar12 + 0x24) & 0x1f) & 1) == 0)) goto LAB_1400cac66;
  }
  else {
    do {
      if ((*(int *)(*plVar16 + 0x24) == 8) && (*(int *)(*plVar16 + 0x28) == 1)) break;
      plVar16 = plVar16 + 2;
    } while (plVar16 != plVar13);
    if (plVar16 == plVar13) goto LAB_1400cae31;
  }
LAB_1400cae9e:
  bVar9 = true;
  bVar21 = true;
LAB_1400cac68:
  if ((bVar8) && (bVar8 = false, plVar19 != (longlong *)0x0)) {
    LOCK();
    plVar13 = plVar19 + 1;
    lVar12 = *plVar13;
    *(int *)plVar13 = (int)*plVar13 + -1;
    UNLOCK();
    if ((int)lVar12 == 1) {
      (**(code **)*plVar19)(plVar19);
      LOCK();
      piVar1 = (int *)((longlong)plVar19 + 0xc);
      iVar11 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar11 == 1) {
        (**(code **)(*plVar19 + 8))(plVar19);
      }
    }
  }
  plVar13 = local_b0;
  if ((bVar9) && (bVar9 = false, local_b0 != (longlong *)0x0)) {
    LOCK();
    plVar16 = local_b0 + 1;
    lVar12 = *plVar16;
    *(int *)plVar16 = (int)*plVar16 + -1;
    UNLOCK();
    if ((int)lVar12 == 1) {
      (**(code **)*local_b0)(local_b0);
      LOCK();
      piVar1 = (int *)((longlong)plVar13 + 0xc);
      iVar11 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar11 == 1) {
        (**(code **)(*plVar13 + 8))(plVar13);
      }
    }
  }
  if (!bVar21) {
    FUN_1400caec0(local_a8,local_c8,local_b4,local_b8);
  }
  if (plVar17 != (longlong *)0x0) {
    LOCK();
    plVar13 = plVar17 + 1;
    lVar12 = *plVar13;
    *(int *)plVar13 = (int)*plVar13 + -1;
    UNLOCK();
    if ((int)lVar12 == 1) {
      (**(code **)*plVar17)(plVar17);
      LOCK();
      piVar1 = (int *)((longlong)plVar17 + 0xc);
      iVar11 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar11 == 1) {
        (**(code **)(*plVar17 + 8))(plVar17);
      }
    }
  }
  if (plVar10 != (longlong *)0x0) {
    LOCK();
    plVar17 = plVar10 + 1;
    lVar12 = *plVar17;
    *(int *)plVar17 = (int)*plVar17 + -1;
    UNLOCK();
    if ((int)lVar12 == 1) {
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
LAB_1400cad79:
  local_c8 = local_c8 + 2;
  if (local_c8 == local_a0) goto LAB_1400cad97;
  goto LAB_1400ca900;
}


=== FUN_1400cb2b0 1400cb2b0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400cb2b0(longlong param_1,undefined8 *param_2,byte param_3)

{
  int *piVar1;
  longlong lVar2;
  longlong lVar3;
  longlong lVar4;
  int iVar5;
  longlong *plVar6;
  longlong *plVar7;
  longlong lVar8;
  longlong *plVar9;
  longlong *plVar10;
  longlong *plVar11;
  undefined8 *puVar12;
  longlong *plVar13;
  undefined1 auStack_e8 [32];
  byte local_c8;
  int local_c4;
  longlong *local_c0;
  longlong *local_b8;
  longlong *local_b0;
  longlong *local_a8;
  longlong *local_a0;
  longlong *local_98;
  longlong *local_90;
  longlong *local_88;
  longlong *plStack_80;
  longlong *local_78;
  longlong *plStack_70;
  longlong *local_68;
  longlong *local_60;
  longlong *plStack_58;
  undefined8 local_50;
  longlong *plStack_48;
  longlong *local_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_e8;
  local_78 = (longlong *)0x0;
  plStack_70 = (longlong *)0x0;
  local_68 = (longlong *)0x0;
  plVar6 = (longlong *)param_2[1];
  plVar7 = (longlong *)0x0;
  local_c8 = param_3;
  plVar11 = local_78;
  for (plVar9 = (longlong *)*param_2; local_78 = plVar11, plVar9 != plVar6; plVar9 = plVar9 + 2) {
    lVar8 = *plVar9;
    if ((((*(longlong *)(lVar8 + 0x78) == 0) || (*(int *)(*(longlong *)(lVar8 + 0x78) + 8) == 0)) &&
        (*(int *)(lVar8 + 0x24) == 6)) &&
       ((*(int *)(lVar8 + 0x28) == 1 &&
        (*(longlong *)(lVar8 + 0x60) - *(longlong *)(lVar8 + 0x58) >> 4 != 0)))) {
      if (plVar7 == local_68) {
        FUN_1400207a0(&local_78,plVar7,plVar9);
        plVar7 = plStack_70;
      }
      else {
        *plVar7 = 0;
        plVar7[1] = 0;
        if (plVar9[1] != 0) {
          LOCK();
          piVar1 = (int *)(plVar9[1] + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        *plVar7 = *plVar9;
        plVar7[1] = plVar9[1];
        plStack_70 = plStack_70 + 2;
        plVar7 = plStack_70;
      }
    }
    plVar11 = local_78;
  }
LAB_1400cb3a0:
  iVar5 = 0;
  local_c4 = 0;
  plVar6 = plVar7;
  local_c0 = plVar7;
  if (plVar11 != plVar7) {
    plVar9 = plVar11;
LAB_1400cb3c0:
    plVar10 = (longlong *)0x0;
    lVar8 = *plVar9;
    if (lVar8 != 0) {
      if ((*(longlong *)(lVar8 + 0x78) == 0) || (*(int *)(*(longlong *)(lVar8 + 0x78) + 8) == 0)) {
        lVar2 = *(longlong *)(lVar8 + 0x60);
        lVar3 = *(longlong *)(lVar2 + -0x10);
        if (*(longlong *)(lVar3 + 0x60) - *(longlong *)(lVar3 + 0x58) >> 4 == 0) {
          plVar13 = plVar11;
          if (plVar11 != plVar6) {
LAB_1400cb400:
            lVar4 = *plVar13;
            if ((((lVar4 == 0) || (lVar8 == lVar4)) ||
                (*(int *)(lVar4 + 0x4c) != *(int *)(lVar3 + 0x4c))) ||
               (((*(int *)(lVar4 + 0x38) != *(int *)(lVar3 + 0x38) ||
                 (*(int *)(lVar4 + 0x3c) != *(int *)(lVar3 + 0x3c))) ||
                (*(int *)(lVar4 + 0x50) != *(int *)(lVar3 + 0x50))))) goto LAB_1400cb431;
            local_60 = (longlong *)FUN_1400f3188(0x40);
            if (local_60 != (longlong *)0x0) {
              *local_60 = 0;
              local_60[1] = 0;
              *(undefined4 *)(local_60 + 1) = 1;
              *(undefined4 *)((longlong)local_60 + 0xc) = 1;
              *local_60 = (longlong)std::_Ref_count_obj2<UndoActionNoteDelete>::vftable;
              local_60[2] = 0;
              local_60[3] = 0;
              local_60[4] = 0;
              local_60[5] = 0;
              local_60[6] = 0;
              local_60[7] = 0;
              *(undefined1 *)(local_60 + 3) = 0;
              local_60[4] = 0;
              local_60[5] = 0;
              local_60[6] = 0;
              local_60[7] = 0;
              local_60[2] = (longlong)UndoActionNoteDelete::vftable;
              plVar10 = local_60;
            }
            plVar6 = plVar10 + 2;
            local_88 = plVar6;
            plStack_80 = plVar10;
            FUN_1400f01f0(plVar6,plVar13);
            lVar8 = *(longlong *)(param_1 + 400);
            if (plVar10 != (longlong *)0x0) {
              LOCK();
              *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
              UNLOCK();
            }
            local_b8 = plVar6;
            local_b0 = plVar10;
            if (((plVar6 != (longlong *)0x0) && (0 < *(int *)(lVar8 + 0x10))) &&
               ((char)plVar10[3] == '\0')) {
              *(undefined1 *)(plVar10 + 3) = 1;
              puVar12 = *(undefined8 **)(lVar8 + 0x30);
              if (puVar12 == *(undefined8 **)(lVar8 + 0x38)) {
                FUN_140020c00(lVar8 + 0x28,puVar12,&local_b8);
              }
              else {
                *puVar12 = 0;
                puVar12[1] = 0;
                if (plVar10 != (longlong *)0x0) {
                  LOCK();
                  *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
                  UNLOCK();
                }
                *puVar12 = plVar6;
                puVar12[1] = plVar10;
                *(longlong *)(lVar8 + 0x30) = *(longlong *)(lVar8 + 0x30) + 0x10;
              }
            }
            plVar6 = local_b0;
            if (local_b0 != (longlong *)0x0) {
              LOCK();
              plVar7 = local_b0 + 1;
              lVar8 = *plVar7;
              *(int *)plVar7 = (int)*plVar7 + -1;
              UNLOCK();
              if ((int)lVar8 == 1) {
                (**(code **)*local_b0)(local_b0);
                LOCK();
                piVar1 = (int *)((longlong)plVar6 + 0xc);
                iVar5 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar5 == 1) {
                  (**(code **)(*plVar6 + 8))(plVar6);
                }
              }
            }
            FUN_140047f70(*(undefined8 *)(param_1 + 0x180),plVar13);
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
                iVar5 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar5 == 1) {
                  (**(code **)(*plVar10 + 8))(plVar10);
                }
              }
            }
            FUN_1400c7520(param_1,lVar2 + -0x10,local_c8 + 2);
            lVar8 = *plVar13;
            if (*(longlong *)(lVar8 + 0x58) != *(longlong *)(lVar8 + 0x60)) {
              do {
                puVar12 = *(undefined8 **)(lVar8 + 0x58);
                if (puVar12[1] != 0) {
                  LOCK();
                  piVar1 = (int *)(puVar12[1] + 8);
                  *piVar1 = *piVar1 + 1;
                  UNLOCK();
                }
                local_88 = (longlong *)*puVar12;
                plStack_80 = (longlong *)puVar12[1];
                plVar6 = (longlong *)FUN_1400f3188(0x40);
                if (plVar6 == (longlong *)0x0) {
                  plVar6 = (longlong *)0x0;
                }
                else {
                  *plVar6 = 0;
                  plVar6[1] = 0;
                  *(undefined4 *)(plVar6 + 1) = 1;
                  *(undefined4 *)((longlong)plVar6 + 0xc) = 1;
                  *plVar6 = (longlong)std::_Ref_count_obj2<UndoActionNoteDelete>::vftable;
                  plVar6[2] = 0;
                  plVar6[3] = 0;
                  plVar6[4] = 0;
                  plVar6[5] = 0;
                  plVar6[6] = 0;
                  plVar6[7] = 0;
                  *(undefined1 *)(plVar6 + 3) = 0;
                  plVar6[4] = 0;
                  plVar6[5] = 0;
                  plVar6[6] = 0;
                  plVar6[7] = 0;
                  plVar6[2] = (longlong)UndoActionNoteDelete::vftable;
                }
                plVar7 = plVar6 + 2;
                local_60 = plVar7;
                plStack_58 = plVar6;
                FUN_1400f01f0(plVar7,&local_88);
                lVar8 = *(longlong *)(param_1 + 400);
                if (plVar6 != (longlong *)0x0) {
                  LOCK();
                  *(int *)(plVar6 + 1) = (int)plVar6[1] + 1;
                  UNLOCK();
                }
                local_a8 = plVar7;
                local_a0 = plVar6;
                if (((plVar7 != (longlong *)0x0) && (0 < *(int *)(lVar8 + 0x10))) &&
                   ((char)plVar6[3] == '\0')) {
                  *(undefined1 *)(plVar6 + 3) = 1;
                  puVar12 = *(undefined8 **)(lVar8 + 0x30);
                  if (puVar12 == *(undefined8 **)(lVar8 + 0x38)) {
                    FUN_140020c00(lVar8 + 0x28,puVar12,&local_a8);
                  }
                  else {
                    *puVar12 = 0;
                    puVar12[1] = 0;
                    if (plVar6 != (longlong *)0x0) {
                      LOCK();
                      *(int *)(plVar6 + 1) = (int)plVar6[1] + 1;
                      UNLOCK();
                    }
                    *puVar12 = plVar7;
                    puVar12[1] = plVar6;
                    *(longlong *)(lVar8 + 0x30) = *(longlong *)(lVar8 + 0x30) + 0x10;
                  }
                }
                plVar7 = local_a0;
                if (local_a0 != (longlong *)0x0) {
                  LOCK();
                  plVar11 = local_a0 + 1;
                  lVar8 = *plVar11;
                  *(int *)plVar11 = (int)*plVar11 + -1;
                  UNLOCK();
                  if ((int)lVar8 == 1) {
                    (**(code **)*local_a0)(local_a0);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar7 + 0xc);
                    iVar5 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    if (iVar5 == 1) {
                      (**(code **)(*plVar7 + 8))(plVar7);
                    }
                  }
                }
                plVar7 = plStack_80;
                lVar8 = *plVar13;
                if (plStack_80 != (longlong *)0x0) {
                  LOCK();
                  *(int *)(plStack_80 + 1) = (int)plStack_80[1] + 1;
                  UNLOCK();
                }
                for (puVar12 = *(undefined8 **)(lVar8 + 0x58);
                    (puVar12 != *(undefined8 **)(lVar8 + 0x60) && ((longlong *)*puVar12 != local_88)
                    ); puVar12 = puVar12 + 2) {
                }
                if (plStack_80 != (longlong *)0x0) {
                  LOCK();
                  plVar11 = plStack_80 + 1;
                  lVar2 = *plVar11;
                  *(int *)plVar11 = (int)*plVar11 + -1;
                  UNLOCK();
                  if ((int)lVar2 == 1) {
                    (**(code **)*plStack_80)(plStack_80);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar7 + 0xc);
                    iVar5 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    if (iVar5 == 1) {
                      (**(code **)(*plVar7 + 8))(plVar7);
                    }
                  }
                }
                if (puVar12 != *(undefined8 **)(lVar8 + 0x60)) {
                  FUN_14004d050(puVar12 + 2,*(undefined8 **)(lVar8 + 0x60),puVar12);
                  FUN_1400206a0(*(longlong *)(lVar8 + 0x60) + -0x10);
                  *(longlong *)(lVar8 + 0x60) = *(longlong *)(lVar8 + 0x60) + -0x10;
                }
                if (plVar6 != (longlong *)0x0) {
                  LOCK();
                  plVar7 = plVar6 + 1;
                  lVar8 = *plVar7;
                  *(int *)plVar7 = (int)*plVar7 + -1;
                  UNLOCK();
                  if ((int)lVar8 == 1) {
                    (**(code **)*plVar6)(plVar6);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar6 + 0xc);
                    iVar5 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    if (iVar5 == 1) {
                      (**(code **)(*plVar6 + 8))(plVar6);
                    }
                  }
                }
                FUN_140047610(*plVar9,&local_88);
                plVar6 = (longlong *)FUN_1400f3188(0x40);
                if (plVar6 == (longlong *)0x0) {
                  plVar6 = (longlong *)0x0;
                }
                else {
                  *plVar6 = 0;
                  plVar6[1] = 0;
                  *(undefined4 *)(plVar6 + 1) = 1;
                  *(undefined4 *)((longlong)plVar6 + 0xc) = 1;
                  *plVar6 = (longlong)std::_Ref_count_obj2<UndoActionNoteInsert>::vftable;
                  plVar6[2] = 0;
                  plVar6[3] = 0;
                  plVar6[4] = 0;
                  plVar6[5] = 0;
                  plVar6[6] = 0;
                  plVar6[7] = 0;
                  *(undefined1 *)(plVar6 + 3) = 0;
                  plVar6[2] = (longlong)UndoActionNoteInsert::vftable;
                  plVar6[4] = 0;
                  plVar6[5] = 0;
                  plVar6[6] = 0;
                  plVar6[7] = 0;
                }
                plVar7 = plVar6 + 2;
                local_60 = plVar7;
                plStack_58 = plVar6;
                FUN_1400f01f0(plVar7,&local_88);
                lVar8 = *(longlong *)(param_1 + 400);
                if (plVar6 != (longlong *)0x0) {
                  LOCK();
                  *(int *)(plVar6 + 1) = (int)plVar6[1] + 1;
                  UNLOCK();
                }
                local_98 = plVar7;
                local_90 = plVar6;
                if (((plVar7 != (longlong *)0x0) && (0 < *(int *)(lVar8 + 0x10))) &&
                   ((char)plVar6[3] == '\0')) {
                  *(undefined1 *)(plVar6 + 3) = 1;
                  puVar12 = *(undefined8 **)(lVar8 + 0x30);
                  if (puVar12 == *(undefined8 **)(lVar8 + 0x38)) {
                    FUN_140020c00(lVar8 + 0x28,puVar12,&local_98);
                  }
                  else {
                    *puVar12 = 0;
                    puVar12[1] = 0;
                    if (plVar6 != (longlong *)0x0) {
                      LOCK();
                      *(int *)(plVar6 + 1) = (int)plVar6[1] + 1;
                      UNLOCK();
                    }
                    *puVar12 = plVar7;
                    puVar12[1] = plVar6;
                    *(longlong *)(lVar8 + 0x30) = *(longlong *)(lVar8 + 0x30) + 0x10;
                  }
                }
                plVar7 = local_90;
                if (local_90 != (longlong *)0x0) {
                  LOCK();
                  plVar11 = local_90 + 1;
                  lVar8 = *plVar11;
                  *(int *)plVar11 = (int)*plVar11 + -1;
                  UNLOCK();
                  if ((int)lVar8 == 1) {
                    (**(code **)*local_90)(local_90);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar7 + 0xc);
                    iVar5 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    if (iVar5 == 1) {
                      (**(code **)(*plVar7 + 8))(plVar7);
                    }
                  }
                }
                if (plVar6 != (longlong *)0x0) {
                  LOCK();
                  plVar7 = plVar6 + 1;
                  lVar8 = *plVar7;
                  *(int *)plVar7 = (int)*plVar7 + -1;
                  UNLOCK();
                  if ((int)lVar8 == 1) {
                    (**(code **)*plVar6)(plVar6);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar6 + 0xc);
                    iVar5 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    if (iVar5 == 1) {
                      (**(code **)(*plVar6 + 8))(plVar6);
                    }
                  }
                }
                plVar6 = plStack_80;
                if (plStack_80 != (longlong *)0x0) {
                  LOCK();
                  plVar7 = plStack_80 + 1;
                  lVar8 = *plVar7;
                  *(int *)plVar7 = (int)*plVar7 + -1;
                  UNLOCK();
                  if ((int)lVar8 == 1) {
                    (**(code **)*plStack_80)(plStack_80);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar6 + 0xc);
                    iVar5 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    if (iVar5 == 1) {
                      (**(code **)(*plVar6 + 8))(plVar6);
                    }
                  }
                }
                lVar8 = *plVar13;
              } while (*(longlong *)(lVar8 + 0x58) != *(longlong *)(lVar8 + 0x60));
            }
            *plVar13 = 0;
            plVar6 = (longlong *)plVar13[1];
            plVar13[1] = 0;
            if (plVar6 != (longlong *)0x0) {
              LOCK();
              plVar7 = plVar6 + 1;
              lVar8 = *plVar7;
              *(int *)plVar7 = (int)*plVar7 + -1;
              UNLOCK();
              if ((int)lVar8 == 1) {
                (**(code **)*plVar6)(plVar6);
                LOCK();
                piVar1 = (int *)((longlong)plVar6 + 0xc);
                iVar5 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar5 == 1) {
                  (**(code **)(*plVar6 + 8))(plVar6);
                }
              }
            }
            local_c4 = local_c4 + 1;
            plVar7 = local_c0;
            plVar6 = plStack_70;
            plVar11 = local_78;
            iVar5 = local_c4;
            goto LAB_1400cb441;
          }
        }
      }
      goto LAB_1400cb43e;
    }
    goto LAB_1400cb441;
  }
  goto LAB_1400cb456;
LAB_1400cb431:
  plVar13 = plVar13 + 2;
  if (plVar13 == plVar6) goto code_r0x0001400cb43a;
  goto LAB_1400cb400;
code_r0x0001400cb43a:
  plVar7 = local_c0;
LAB_1400cb43e:
  iVar5 = local_c4;
LAB_1400cb441:
  plVar9 = plVar9 + 2;
  if (plVar9 == plVar7) goto code_r0x0001400cb44e;
  goto LAB_1400cb3c0;
code_r0x0001400cb44e:
  plVar7 = plVar6;
  if (iVar5 == 0) {
LAB_1400cb456:
    local_50 = 0;
    plStack_48 = (longlong *)0x0;
    local_40 = (longlong *)0x0;
    if (plVar11 != plVar6) {
      plVar9 = (longlong *)0x0;
      do {
        if (*plVar11 != 0) {
          if (plVar9 == local_40) {
            FUN_1400207a0(&local_50,plVar9,plVar11);
            plVar9 = plStack_48;
          }
          else {
            *plVar9 = 0;
            plVar9[1] = 0;
            if (plVar11[1] != 0) {
              LOCK();
              piVar1 = (int *)(plVar11[1] + 8);
              *piVar1 = *piVar1 + 1;
              UNLOCK();
            }
            *plVar9 = *plVar11;
            plVar9[1] = plVar11[1];
            plStack_48 = plStack_48 + 2;
            plVar9 = plStack_48;
          }
        }
        plVar11 = plVar11 + 2;
      } while (plVar11 != plVar6);
    }
    FUN_1401643b8(param_1,0,0x7005,0);
    FUN_140048f50(*(undefined8 *)(param_1 + 0x180),&local_50);
    FUN_1400201d0(&local_50);
    FUN_1400201d0(&local_78);
    return 1;
  }
  goto LAB_1400cb3a0;
}


=== FUN_1400cbaf0 1400cbaf0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400cbaf0(longlong param_1,int param_2)

{
  int *piVar1;
  longlong *plVar2;
  longlong *plVar3;
  longlong *plVar4;
  int iVar5;
  undefined8 *puVar6;
  int iVar7;
  longlong lVar8;
  longlong *plVar9;
  longlong lVar10;
  longlong lVar11;
  longlong lVar12;
  longlong *plVar13;
  longlong *plVar14;
  longlong *plVar15;
  longlong *plVar16;
  bool bVar17;
  undefined1 auStack_128 [32];
  longlong local_108;
  longlong *local_100;
  int local_f8;
  longlong local_f0;
  longlong *local_e8;
  longlong *plStack_e0;
  longlong *local_d8;
  longlong *local_d0;
  longlong *local_c8;
  longlong *local_c0;
  longlong *local_b8;
  longlong *local_b0;
  longlong *local_a8;
  longlong local_a0;
  longlong *plStack_98;
  longlong *local_90;
  longlong *plStack_88;
  undefined8 local_80;
  undefined8 local_78;
  longlong *plStack_70;
  longlong *local_68;
  longlong *local_60;
  longlong *plStack_58;
  longlong *local_50;
  longlong local_48;
  longlong *plStack_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_128;
  local_60 = (longlong *)0x0;
  plStack_58 = (longlong *)0x0;
  local_50 = (longlong *)0x0;
  local_78 = 0;
  plStack_70 = (longlong *)0x0;
  local_68 = (longlong *)0x0;
  plVar14 = *(longlong **)(*(longlong *)(param_1 + 0x180) + 0x330);
  plVar9 = *(longlong **)(*(longlong *)(param_1 + 0x180) + 0x328);
  plVar15 = (longlong *)0x0;
  local_108 = param_1;
  local_f8 = param_2;
  if (plVar9 != plVar14) {
    do {
      lVar8 = *plVar9;
      if ((((*(longlong *)(lVar8 + 0x78) == 0) || (*(int *)(*(longlong *)(lVar8 + 0x78) + 8) == 0))
          && (*(int *)(lVar8 + 0x24) == 6)) &&
         ((*(int *)(lVar8 + 0x28) == 1 &&
          (*(longlong *)(lVar8 + 0x60) - *(longlong *)(lVar8 + 0x58) >> 4 != 0)))) {
        if (plVar15 == local_50) {
          FUN_1400207a0(&local_60,plVar15,plVar9);
          plVar15 = plStack_58;
        }
        else {
          *plVar15 = 0;
          plVar15[1] = 0;
          if (plVar9[1] != 0) {
            LOCK();
            piVar1 = (int *)(plVar9[1] + 8);
            *piVar1 = *piVar1 + 1;
            UNLOCK();
          }
          *plVar15 = *plVar9;
          plVar15[1] = plVar9[1];
          plStack_58 = plStack_58 + 2;
          plVar15 = plStack_58;
        }
      }
      plVar9 = plVar9 + 2;
    } while (plVar9 != plVar14);
  }
  plVar14 = local_60;
  local_100 = plVar15;
  if (local_60 == plVar15) {
LAB_1400cc49d:
    FUN_140048f50(*(undefined8 *)(param_1 + 0x180),&local_78);
    FUN_1400201d0(&local_78);
    FUN_1400201d0(&local_60);
    return 1;
  }
LAB_1400cbc11:
  local_f0 = 0;
  lVar8 = *(longlong *)(*plVar14 + 0x60);
  if (*(longlong *)(lVar8 + -8) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(lVar8 + -8) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  local_48 = *(longlong *)(lVar8 + -0x10);
  local_d8 = *(longlong **)(lVar8 + -8);
  plVar9 = *(longlong **)(*plVar14 + 0x58);
  while( true ) {
    plStack_40 = local_d8;
    if (plVar9 == *(longlong **)(*plVar14 + 0x60)) break;
    if ((*(int *)(*plVar9 + 0x4c) == local_f8) && (*plVar9 != local_48)) {
      local_a0 = 0;
      plStack_98 = (longlong *)0x0;
      FUN_14004cee0(&local_a0);
      lVar12 = local_a0;
      *(undefined4 *)(local_a0 + 0x24) = 6;
      *(undefined4 *)(local_a0 + 0x28) = 1;
      *(undefined4 *)(local_a0 + 0x4c) = *(undefined4 *)(*plVar9 + 0x4c);
      *(undefined4 *)(local_a0 + 0x38) = *(undefined4 *)(*plVar9 + 0x38);
      *(undefined4 *)(local_a0 + 0x3c) = *(undefined4 *)(*plVar9 + 0x3c);
      *(undefined4 *)(local_a0 + 0x40) = *(undefined4 *)(*plVar9 + 0x40);
      *(undefined4 *)(local_a0 + 0x50) = *(undefined4 *)(*plVar9 + 0x50);
      lVar8 = *(longlong *)(param_1 + 0x180);
      piVar1 = (int *)(lVar8 + 0x418);
      *piVar1 = *piVar1 + 1;
      *(undefined4 *)(local_a0 + 0x20) = *(undefined4 *)(lVar8 + 0x418);
      lVar8 = *(longlong *)(param_1 + 0x180);
      *(undefined8 *)(local_a0 + 0x70) = 0;
      plVar16 = *(longlong **)(local_a0 + 0x78);
      *(undefined8 *)(local_a0 + 0x78) = 0;
      if (plVar16 != (longlong *)0x0) {
        LOCK();
        piVar1 = (int *)((longlong)plVar16 + 0xc);
        iVar7 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar7 == 1) {
          (**(code **)(*plVar16 + 8))();
        }
      }
      plVar16 = *(longlong **)(lVar8 + 0x330);
      if (plVar16 == *(longlong **)(lVar8 + 0x338)) {
        FUN_1400207a0(lVar8 + 0x328,plVar16,&local_a0);
        lVar12 = local_a0;
      }
      else {
        *plVar16 = 0;
        plVar16[1] = 0;
        if (plStack_98 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_98 + 1) = (int)plStack_98[1] + 1;
          UNLOCK();
        }
        *plVar16 = lVar12;
        plVar16[1] = (longlong)plStack_98;
        *(longlong *)(lVar8 + 0x330) = *(longlong *)(lVar8 + 0x330) + 0x10;
      }
      plVar16 = plStack_98;
      local_e8 = (longlong *)FUN_1400f3188(0x40);
      if (local_e8 == (longlong *)0x0) {
        plVar13 = (longlong *)0x0;
      }
      else {
        *local_e8 = 0;
        local_e8[1] = 0;
        *(undefined4 *)(local_e8 + 1) = 1;
        *(undefined4 *)((longlong)local_e8 + 0xc) = 1;
        *local_e8 = (longlong)std::_Ref_count_obj2<UndoActionNoteInsert>::vftable;
        local_e8[2] = 0;
        local_e8[3] = 0;
        local_e8[4] = 0;
        local_e8[5] = 0;
        local_e8[6] = 0;
        local_e8[7] = 0;
        *(undefined1 *)(local_e8 + 3) = 0;
        local_e8[2] = (longlong)UndoActionNoteInsert::vftable;
        local_e8[4] = 0;
        local_e8[5] = 0;
        local_e8[6] = 0;
        local_e8[7] = 0;
        plVar13 = local_e8;
      }
      plVar2 = plVar13 + 2;
      local_90 = plVar2;
      plStack_88 = plVar13;
      FUN_140007970(plVar13 + 4,&local_a0);
      local_e8 = (longlong *)0x0;
      plStack_e0 = (longlong *)0x0;
      lVar8 = *(longlong *)(lVar12 + 0x78);
      if ((lVar8 == 0) || (iVar7 = *(int *)(lVar8 + 8), iVar7 == 0)) goto LAB_1400cbe28;
      goto LAB_1400cbe06;
    }
    local_f0 = local_f0 + 1;
    plVar9 = plVar9 + 2;
  }
  goto LAB_1400cc44d;
  while (iVar7 != 0) {
LAB_1400cbe06:
    LOCK();
    iVar5 = *(int *)(lVar8 + 8);
    bVar17 = iVar7 == iVar5;
    if (bVar17) {
      *(int *)(lVar8 + 8) = iVar7 + 1;
    }
    else {
      iVar7 = iVar5;
    }
    UNLOCK();
    if (bVar17) {
      local_e8 = *(longlong **)(lVar12 + 0x70);
      plStack_e0 = *(longlong **)(lVar12 + 0x78);
      break;
    }
  }
LAB_1400cbe28:
  FUN_140004910(plVar13 + 6,&local_e8);
  plVar4 = plStack_e0;
  if (plStack_e0 != (longlong *)0x0) {
    LOCK();
    plVar3 = plStack_e0 + 1;
    lVar8 = *plVar3;
    *(int *)plVar3 = (int)*plVar3 + -1;
    UNLOCK();
    if ((int)lVar8 == 1) {
      (**(code **)*plStack_e0)(plStack_e0);
      LOCK();
      piVar1 = (int *)((longlong)plVar4 + 0xc);
      iVar7 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar7 == 1) {
        (**(code **)(*plVar4 + 8))(plVar4);
      }
    }
  }
  lVar8 = *(longlong *)(local_108 + 400);
  if (plVar13 != (longlong *)0x0) {
    LOCK();
    *(int *)(plVar13 + 1) = (int)plVar13[1] + 1;
    UNLOCK();
  }
  local_d0 = plVar2;
  local_c8 = plVar13;
  if (((plVar2 != (longlong *)0x0) && (0 < *(int *)(lVar8 + 0x10))) && ((char)plVar13[3] == '\0')) {
    *(undefined1 *)(plVar13 + 3) = 1;
    puVar6 = *(undefined8 **)(lVar8 + 0x30);
    if (puVar6 == *(undefined8 **)(lVar8 + 0x38)) {
      FUN_140020c00(lVar8 + 0x28,puVar6,&local_d0);
    }
    else {
      *puVar6 = 0;
      puVar6[1] = 0;
      if (plVar13 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar13 + 1) = (int)plVar13[1] + 1;
        UNLOCK();
      }
      *puVar6 = plVar2;
      puVar6[1] = plVar13;
      *(longlong *)(lVar8 + 0x30) = *(longlong *)(lVar8 + 0x30) + 0x10;
    }
  }
  plVar2 = local_c8;
  if (local_c8 != (longlong *)0x0) {
    LOCK();
    plVar4 = local_c8 + 1;
    lVar8 = *plVar4;
    *(int *)plVar4 = (int)*plVar4 + -1;
    UNLOCK();
    if ((int)lVar8 == 1) {
      (**(code **)*local_c8)(local_c8);
      LOCK();
      piVar1 = (int *)((longlong)plVar2 + 0xc);
      iVar7 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar7 == 1) {
        (**(code **)(*plVar2 + 8))(plVar2);
      }
    }
  }
  if (plVar13 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar13 + 1;
    lVar8 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar8 == 1) {
      (**(code **)*plVar13)(plVar13);
      LOCK();
      piVar1 = (int *)((longlong)plVar13 + 0xc);
      iVar7 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar7 == 1) {
        (**(code **)(*plVar13 + 8))(plVar13);
      }
    }
  }
  FUN_1400c7520(local_108,plVar9,5);
  lVar12 = local_108;
  lVar8 = *plVar14;
  lVar10 = (local_f0 + 1) * 0x10 + *(longlong *)(lVar8 + 0x58);
  if (lVar10 != *(longlong *)(lVar8 + 0x60)) {
    do {
      local_e8 = (longlong *)FUN_1400f3188(0x40);
      if (local_e8 == (longlong *)0x0) {
        plVar9 = (longlong *)0x0;
      }
      else {
        *local_e8 = 0;
        local_e8[1] = 0;
        *(undefined4 *)(local_e8 + 1) = 1;
        *(undefined4 *)((longlong)local_e8 + 0xc) = 1;
        *local_e8 = (longlong)std::_Ref_count_obj2<UndoActionNoteDelete>::vftable;
        local_e8[2] = 0;
        local_e8[3] = 0;
        local_e8[4] = 0;
        local_e8[5] = 0;
        local_e8[6] = 0;
        local_e8[7] = 0;
        *(undefined1 *)(local_e8 + 3) = 0;
        local_e8[4] = 0;
        local_e8[5] = 0;
        local_e8[6] = 0;
        local_e8[7] = 0;
        local_e8[2] = (longlong)UndoActionNoteDelete::vftable;
        plVar9 = local_e8;
      }
      plVar15 = plVar9 + 2;
      local_90 = plVar15;
      plStack_88 = plVar9;
      FUN_1400f01f0(plVar15,lVar10);
      lVar8 = *(longlong *)(lVar12 + 400);
      if (plVar9 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar9 + 1) = (int)plVar9[1] + 1;
        UNLOCK();
      }
      local_c0 = plVar15;
      local_b8 = plVar9;
      if (((plVar15 != (longlong *)0x0) && (0 < *(int *)(lVar8 + 0x10))) &&
         ((char)plVar9[3] == '\0')) {
        *(undefined1 *)(plVar9 + 3) = 1;
        puVar6 = *(undefined8 **)(lVar8 + 0x30);
        if (puVar6 == *(undefined8 **)(lVar8 + 0x38)) {
          FUN_140020c00(lVar8 + 0x28,puVar6,&local_c0);
        }
        else {
          *puVar6 = 0;
          puVar6[1] = 0;
          if (plVar9 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar9 + 1) = (int)plVar9[1] + 1;
            UNLOCK();
          }
          *puVar6 = plVar15;
          puVar6[1] = plVar9;
          *(longlong *)(lVar8 + 0x30) = *(longlong *)(lVar8 + 0x30) + 0x10;
        }
      }
      plVar15 = local_b8;
      if (local_b8 != (longlong *)0x0) {
        LOCK();
        plVar16 = local_b8 + 1;
        lVar8 = *plVar16;
        *(int *)plVar16 = (int)*plVar16 + -1;
        UNLOCK();
        if ((int)lVar8 == 1) {
          (**(code **)*local_b8)(local_b8);
          LOCK();
          piVar1 = (int *)((longlong)plVar15 + 0xc);
          iVar7 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar7 == 1) {
            (**(code **)(*plVar15 + 8))(plVar15);
          }
        }
      }
      if (plVar9 != (longlong *)0x0) {
        LOCK();
        plVar15 = plVar9 + 1;
        lVar8 = *plVar15;
        *(int *)plVar15 = (int)*plVar15 + -1;
        UNLOCK();
        if ((int)lVar8 == 1) {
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
      lVar10 = lVar10 + 0x10;
      lVar8 = *plVar14;
    } while (lVar10 != *(longlong *)(lVar8 + 0x60));
    plVar15 = local_100;
    plVar16 = plStack_98;
  }
  lVar12 = local_f0;
  plVar9 = *(longlong **)(lVar8 + 0x60);
  plVar13 = (longlong *)((local_f0 + 1) * 0x10 + *(longlong *)(lVar8 + 0x58));
  local_90 = (longlong *)0x0;
  plStack_88 = (longlong *)0x0;
  local_80 = 0;
  if ((longlong)plVar9 - (longlong)plVar13 >> 4 != 0) {
    FUN_1400adcc0(&local_90);
    plStack_88 = local_90;
    for (; plVar13 != plVar9; plVar13 = plVar13 + 2) {
      *plStack_88 = 0;
      plStack_88[1] = 0;
      if (plVar13[1] != 0) {
        LOCK();
        piVar1 = (int *)(plVar13[1] + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      *plStack_88 = *plVar13;
      plStack_88[1] = plVar13[1];
      plStack_88 = plStack_88 + 2;
    }
  }
  FUN_1400477a0(local_a0,&local_90);
  FUN_1400201d0(&local_90);
  lVar10 = local_108;
  lVar8 = *plVar14;
  lVar11 = (lVar12 + 1) * 0x10 + *(longlong *)(lVar8 + 0x58);
  if (lVar11 != *(longlong *)(lVar8 + 0x60)) {
    do {
      local_e8 = (longlong *)FUN_1400f3188(0x40);
      if (local_e8 == (longlong *)0x0) {
        plVar9 = (longlong *)0x0;
      }
      else {
        *local_e8 = 0;
        local_e8[1] = 0;
        *(undefined4 *)(local_e8 + 1) = 1;
        *(undefined4 *)((longlong)local_e8 + 0xc) = 1;
        *local_e8 = (longlong)std::_Ref_count_obj2<UndoActionNoteInsert>::vftable;
        local_e8[2] = 0;
        local_e8[3] = 0;
        local_e8[4] = 0;
        local_e8[5] = 0;
        local_e8[6] = 0;
        local_e8[7] = 0;
        *(undefined1 *)(local_e8 + 3) = 0;
        local_e8[2] = (longlong)UndoActionNoteInsert::vftable;
        local_e8[4] = 0;
        local_e8[5] = 0;
        local_e8[6] = 0;
        local_e8[7] = 0;
        plVar9 = local_e8;
      }
      plVar15 = plVar9 + 2;
      local_90 = plVar15;
      plStack_88 = plVar9;
      FUN_1400f01f0(plVar15,lVar11);
      lVar8 = *(longlong *)(lVar10 + 400);
      if (plVar9 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar9 + 1) = (int)plVar9[1] + 1;
        UNLOCK();
      }
      local_b0 = plVar15;
      local_a8 = plVar9;
      if (((plVar15 != (longlong *)0x0) && (0 < *(int *)(lVar8 + 0x10))) &&
         ((char)plVar9[3] == '\0')) {
        *(undefined1 *)(plVar9 + 3) = 1;
        puVar6 = *(undefined8 **)(lVar8 + 0x30);
        if (puVar6 == *(undefined8 **)(lVar8 + 0x38)) {
          FUN_140020c00(lVar8 + 0x28,puVar6,&local_b0);
        }
        else {
          *puVar6 = 0;
          puVar6[1] = 0;
          if (plVar9 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar9 + 1) = (int)plVar9[1] + 1;
            UNLOCK();
          }
          *puVar6 = plVar15;
          puVar6[1] = plVar9;
          *(longlong *)(lVar8 + 0x30) = *(longlong *)(lVar8 + 0x30) + 0x10;
        }
      }
      plVar15 = local_a8;
      if (local_a8 != (longlong *)0x0) {
        LOCK();
        plVar16 = local_a8 + 1;
        lVar8 = *plVar16;
        *(int *)plVar16 = (int)*plVar16 + -1;
        UNLOCK();
        if ((int)lVar8 == 1) {
          (**(code **)*local_a8)(local_a8);
          LOCK();
          piVar1 = (int *)((longlong)plVar15 + 0xc);
          iVar7 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar7 == 1) {
            (**(code **)(*plVar15 + 8))(plVar15);
          }
        }
      }
      if (plVar9 != (longlong *)0x0) {
        LOCK();
        plVar15 = plVar9 + 1;
        lVar8 = *plVar15;
        *(int *)plVar15 = (int)*plVar15 + -1;
        UNLOCK();
        if ((int)lVar8 == 1) {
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
      lVar11 = lVar11 + 0x10;
      lVar8 = *plVar14;
    } while (lVar11 != *(longlong *)(lVar8 + 0x60));
    lVar12 = local_f0;
    plVar15 = local_100;
    plVar16 = plStack_98;
  }
  lVar10 = *(longlong *)(lVar8 + 0x60);
  if ((lVar12 + 1) * 0x10 + *(longlong *)(lVar8 + 0x58) != lVar10) {
    lVar11 = FUN_14004d050(lVar10,lVar10);
    lVar12 = *(longlong *)(lVar8 + 0x60);
    for (lVar10 = lVar11; lVar10 != lVar12; lVar10 = lVar10 + 0x10) {
      FUN_1400206a0(lVar10);
    }
    *(longlong *)(lVar8 + 0x60) = lVar11;
  }
  if (plStack_70 == local_68) {
    FUN_1400207a0(&local_78,plStack_70,plVar14);
  }
  else {
    *plStack_70 = 0;
    plStack_70[1] = 0;
    if (plVar14[1] != 0) {
      LOCK();
      piVar1 = (int *)(plVar14[1] + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    *plStack_70 = *plVar14;
    plStack_70[1] = plVar14[1];
    plStack_70 = plStack_70 + 2;
  }
  if (plStack_70 == local_68) {
    FUN_1400207a0(&local_78,plStack_70,&local_a0);
    plVar16 = plStack_98;
  }
  else {
    *plStack_70 = 0;
    plStack_70[1] = 0;
    if (plVar16 != (longlong *)0x0) {
      LOCK();
      *(int *)(plVar16 + 1) = (int)plVar16[1] + 1;
      UNLOCK();
    }
    *plStack_70 = local_a0;
    plStack_70[1] = (longlong)plVar16;
    plStack_70 = plStack_70 + 2;
  }
  if (plVar16 != (longlong *)0x0) {
    LOCK();
    plVar9 = plVar16 + 1;
    lVar8 = *plVar9;
    *(int *)plVar9 = (int)*plVar9 + -1;
    UNLOCK();
    if ((int)lVar8 == 1) {
      (**(code **)*plVar16)(plVar16);
      LOCK();
      piVar1 = (int *)((longlong)plVar16 + 0xc);
      iVar7 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar7 == 1) {
        (**(code **)(*plVar16 + 8))(plVar16);
      }
    }
  }
  param_1 = local_108;
LAB_1400cc44d:
  plVar9 = local_d8;
  if (local_d8 != (longlong *)0x0) {
    LOCK();
    plVar16 = local_d8 + 1;
    lVar8 = *plVar16;
    *(int *)plVar16 = (int)*plVar16 + -1;
    UNLOCK();
    if ((int)lVar8 == 1) {
      (**(code **)*local_d8)(local_d8);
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
  plVar14 = plVar14 + 2;
  if (plVar14 == plVar15) goto LAB_1400cc49d;
  goto LAB_1400cbc11;
}


=== FUN_1400ce940 1400ce940

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8
FUN_1400ce940(longlong param_1,undefined8 param_2,undefined4 param_3,undefined4 param_4,
             undefined4 param_5,undefined8 param_6)

{
  undefined1 auStack_68 [32];
  longlong local_48;
  undefined4 local_40;
  undefined4 local_3c;
  undefined4 local_38;
  undefined8 *local_30;
  undefined8 local_28;
  ulonglong local_20;
  
  local_20 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  local_38 = param_5;
  local_30 = (undefined8 *)0x0;
  local_28 = 0;
  local_48 = param_1;
  local_40 = param_3;
  local_3c = param_4;
  local_30 = (undefined8 *)FUN_1400f3188(0x30);
  *local_30 = local_30;
  local_30[1] = local_30;
  local_30[2] = local_30;
  *(undefined2 *)(local_30 + 3) = 0x101;
  FUN_1400cea00(&local_48,param_2,param_6);
  FUN_1400ad3a0(param_1,*local_30);
  FUN_140048f50(*(undefined8 *)(param_1 + 0x180),param_2);
  FUN_1400acc80(&local_30);
  return 1;
}


=== FUN_1400cc4f0 1400cc4f0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400cc4f0(longlong param_1,longlong *param_2)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  uint uVar4;
  longlong lVar5;
  undefined8 *puVar6;
  longlong *plVar7;
  longlong *plVar8;
  longlong *plVar9;
  longlong *plVar10;
  longlong lVar11;
  longlong *plVar12;
  undefined1 auStack_108 [32];
  longlong *local_e8;
  longlong *local_e0;
  longlong local_d8;
  longlong *local_d0;
  longlong *local_c8;
  longlong *local_c0;
  longlong *local_b8;
  longlong *local_b0;
  undefined4 local_a8;
  undefined4 uStack_a4;
  undefined4 uStack_a0;
  undefined4 uStack_9c;
  undefined1 local_98 [8];
  longlong *local_90;
  undefined8 local_88;
  undefined8 uStack_80;
  longlong *local_78;
  longlong *plStack_70;
  longlong *local_68;
  longlong local_60;
  longlong *plStack_58;
  undefined8 local_50;
  longlong *plStack_48;
  longlong *local_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_108;
  local_78 = (longlong *)0x0;
  plStack_70 = (longlong *)0x0;
  local_68 = (longlong *)0x0;
  local_50 = 0;
  plStack_48 = (longlong *)0x0;
  local_40 = (longlong *)0x0;
  plVar9 = (longlong *)param_2[1];
  local_d8 = param_1;
  for (plVar10 = (longlong *)*param_2; plVar10 != plVar9; plVar10 = plVar10 + 2) {
    lVar11 = *plVar10;
    if ((((*(longlong *)(lVar11 + 0x78) == 0) || (*(int *)(*(longlong *)(lVar11 + 0x78) + 8) == 0))
        && (*(int *)(lVar11 + 0x24) == 6)) &&
       ((*(int *)(lVar11 + 0x28) == 1 &&
        (*(longlong *)(lVar11 + 0x60) - *(longlong *)(lVar11 + 0x58) >> 4 != 0)))) {
      if (plStack_70 == local_68) {
        FUN_1400207a0(&local_78,plStack_70,plVar10);
      }
      else {
        *plStack_70 = 0;
        plStack_70[1] = 0;
        if (plVar10[1] != 0) {
          LOCK();
          piVar1 = (int *)(plVar10[1] + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        *plStack_70 = *plVar10;
        plStack_70[1] = plVar10[1];
        plStack_70 = plStack_70 + 2;
      }
    }
  }
  local_e8 = (longlong *)*param_2;
  plVar9 = (longlong *)param_2[1];
  local_d0 = plVar9;
  if (local_e8 != plVar9) {
    do {
      local_60 = 0;
      plStack_58 = (longlong *)0x0;
      lVar11 = *local_e8;
      uVar4 = *(uint *)(lVar11 + 0x24);
      if (((0xc < uVar4) || ((0x1760U >> (uVar4 & 0x1f) & 1) == 0)) ||
         (plVar10 = local_e8, *(longlong *)(lVar11 + 0x58) != *(longlong *)(lVar11 + 0x60))) {
        if ((uVar4 - 1 < 4) || (uVar4 == 7)) {
          for (plVar10 = *(longlong **)(lVar11 + 0x58); plVar10 != *(longlong **)(lVar11 + 0x60);
              plVar10 = plVar10 + 2) {
            if (*(int *)(*plVar10 + 0x24) == 7) {
              if (plVar10[1] != 0) {
                LOCK();
                piVar1 = (int *)(plVar10[1] + 8);
                *piVar1 = *piVar1 + 1;
                UNLOCK();
              }
              plVar12 = (longlong *)plVar10[1];
              lVar11 = *plVar10;
              goto LAB_1400cc67c;
            }
          }
LAB_1400cc676:
          plVar12 = (longlong *)0x0;
          lVar11 = 0;
LAB_1400cc67c:
          local_60 = lVar11;
          plStack_58 = plVar12;
          if (lVar11 != 0) {
            plVar10 = *(longlong **)(lVar11 + 0x60);
            plVar7 = *(longlong **)(lVar11 + 0x58);
            for (plVar8 = plVar7;
                (plVar8 != plVar10 &&
                ((*(int *)(*plVar8 + 0x24) != 8 || (*(int *)(*plVar8 + 0x28) != 1))));
                plVar8 = plVar8 + 2) {
            }
            if (plVar8 == plVar10) {
              if (plVar7 != plVar10) {
                do {
                  if ((*(int *)(*plVar7 + 0x24) == 9) && (*(int *)(*plVar7 + 0x28) == 1)) break;
                  plVar7 = plVar7 + 2;
                } while (plVar7 != plVar10);
                if (plVar7 != plVar10) goto LAB_1400ccd69;
              }
              local_e0 = local_78;
              if (local_78 != plStack_70) {
                plVar10 = local_78;
LAB_1400cc700:
                lVar5 = *plVar10;
                if ((((*local_e8 == lVar5) || (*(int *)(lVar5 + 0x4c) != *(int *)(lVar11 + 0x4c)))
                    || (*(int *)(lVar5 + 0x38) != *(int *)(lVar11 + 0x38))) ||
                   ((*(int *)(lVar5 + 0x3c) != *(int *)(lVar11 + 0x3c) ||
                    (*(int *)(lVar5 + 0x50) != *(int *)(lVar11 + 0x50))))) goto LAB_1400cc840;
                lVar5 = *(longlong *)(*(longlong *)(lVar5 + 0x60) + -0x10);
                plVar7 = *(longlong **)(lVar5 + 0x60);
                plVar8 = *(longlong **)(lVar5 + 0x58);
                if (plVar8 != plVar7) {
                  while (*(int *)(*plVar8 + 0x24) != 7) {
                    plVar8 = plVar8 + 2;
                    if (plVar8 == plVar7) goto LAB_1400cc776;
                  }
                  goto LAB_1400cc840;
                }
LAB_1400cc776:
                local_e0 = plVar10;
                plVar9 = (longlong *)FUN_1400f3188(0x40);
                if (plVar9 == (longlong *)0x0) {
                  plVar9 = (longlong *)0x0;
                }
                else {
                  *plVar9 = 0;
                  plVar9[1] = 0;
                  *(undefined4 *)(plVar9 + 1) = 1;
                  *(undefined4 *)((longlong)plVar9 + 0xc) = 1;
                  *plVar9 = (longlong)std::_Ref_count_obj2<UndoActionNoteDelete>::vftable;
                  plVar9[2] = 0;
                  plVar9[3] = 0;
                  plVar9[4] = 0;
                  plVar9[5] = 0;
                  plVar9[6] = 0;
                  plVar9[7] = 0;
                  *(undefined1 *)(plVar9 + 3) = 0;
                  plVar9[4] = 0;
                  plVar9[5] = 0;
                  plVar9[6] = 0;
                  plVar9[7] = 0;
                  plVar9[2] = (longlong)UndoActionNoteDelete::vftable;
                }
                plVar7 = plVar9 + 2;
                local_88 = plVar7;
                uStack_80 = plVar9;
                FUN_1400f01f0(plVar7,plVar10);
                lVar5 = *(longlong *)(param_1 + 400);
                if (plVar9 != (longlong *)0x0) {
                  LOCK();
                  *(int *)(plVar9 + 1) = (int)plVar9[1] + 1;
                  UNLOCK();
                }
                local_c8 = plVar7;
                local_c0 = plVar9;
                if (((plVar7 != (longlong *)0x0) && (0 < *(int *)(lVar5 + 0x10))) &&
                   ((char)plVar9[3] == '\0')) {
                  *(undefined1 *)(plVar9 + 3) = 1;
                  puVar6 = *(undefined8 **)(lVar5 + 0x30);
                  if (puVar6 == *(undefined8 **)(lVar5 + 0x38)) {
                    FUN_140020c00(lVar5 + 0x28,puVar6,&local_c8);
                  }
                  else {
                    *puVar6 = 0;
                    puVar6[1] = 0;
                    if (plVar9 != (longlong *)0x0) {
                      LOCK();
                      *(int *)(plVar9 + 1) = (int)plVar9[1] + 1;
                      UNLOCK();
                    }
                    *puVar6 = plVar7;
                    puVar6[1] = plVar9;
                    *(longlong *)(lVar5 + 0x30) = *(longlong *)(lVar5 + 0x30) + 0x10;
                  }
                }
                plVar7 = local_c0;
                if (local_c0 != (longlong *)0x0) {
                  LOCK();
                  plVar8 = local_c0 + 1;
                  lVar5 = *plVar8;
                  *(int *)plVar8 = (int)*plVar8 + -1;
                  UNLOCK();
                  if ((int)lVar5 == 1) {
                    (**(code **)*local_c0)(local_c0);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar7 + 0xc);
                    iVar3 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    if (iVar3 == 1) {
                      (**(code **)(*plVar7 + 8))(plVar7);
                    }
                  }
                }
                FUN_140048040(*(undefined8 *)(param_1 + 0x180),local_98,plVar10);
                plVar7 = local_90;
                if (local_90 != (longlong *)0x0) {
                  LOCK();
                  plVar8 = local_90 + 1;
                  lVar5 = *plVar8;
                  *(int *)plVar8 = (int)*plVar8 + -1;
                  UNLOCK();
                  if ((int)lVar5 == 1) {
                    (**(code **)*local_90)(local_90);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar7 + 0xc);
                    iVar3 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    if (iVar3 == 1) {
                      (**(code **)(*plVar7 + 8))(plVar7);
                    }
                  }
                }
                if (plVar9 != (longlong *)0x0) {
                  LOCK();
                  plVar7 = plVar9 + 1;
                  lVar5 = *plVar7;
                  *(int *)plVar7 = (int)*plVar7 + -1;
                  UNLOCK();
                  if ((int)lVar5 == 1) {
                    (**(code **)*plVar9)(plVar9);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar9 + 0xc);
                    iVar3 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    if (iVar3 == 1) {
                      (**(code **)(*plVar9 + 8))(plVar9);
                    }
                  }
                }
                FUN_140047610(lVar11,plVar10);
                plVar9 = (longlong *)FUN_1400f3188(0x40);
                if (plVar9 == (longlong *)0x0) {
                  plVar9 = (longlong *)0x0;
                }
                else {
                  *plVar9 = 0;
                  plVar9[1] = 0;
                  *(undefined4 *)(plVar9 + 1) = 1;
                  *(undefined4 *)((longlong)plVar9 + 0xc) = 1;
                  *plVar9 = (longlong)std::_Ref_count_obj2<UndoActionNoteInsert>::vftable;
                  plVar9[2] = 0;
                  plVar9[3] = 0;
                  plVar9[4] = 0;
                  plVar9[5] = 0;
                  plVar9[6] = 0;
                  plVar9[7] = 0;
                  *(undefined1 *)(plVar9 + 3) = 0;
                  plVar9[2] = (longlong)UndoActionNoteInsert::vftable;
                  plVar9[4] = 0;
                  plVar9[5] = 0;
                  plVar9[6] = 0;
                  plVar9[7] = 0;
                }
                plVar7 = plVar9 + 2;
                local_88 = plVar7;
                uStack_80 = plVar9;
                FUN_1400f01f0(plVar7,plVar10);
                lVar5 = *(longlong *)(param_1 + 400);
                if (plVar9 != (longlong *)0x0) {
                  LOCK();
                  *(int *)(plVar9 + 1) = (int)plVar9[1] + 1;
                  UNLOCK();
                }
                local_b8 = plVar7;
                local_b0 = plVar9;
                if (((plVar7 != (longlong *)0x0) && (0 < *(int *)(lVar5 + 0x10))) &&
                   ((char)plVar9[3] == '\0')) {
                  *(undefined1 *)(plVar9 + 3) = 1;
                  puVar6 = *(undefined8 **)(lVar5 + 0x30);
                  if (puVar6 == *(undefined8 **)(lVar5 + 0x38)) {
                    FUN_140020c00(lVar5 + 0x28,puVar6,&local_b8);
                  }
                  else {
                    *puVar6 = 0;
                    puVar6[1] = 0;
                    if (plVar9 != (longlong *)0x0) {
                      LOCK();
                      *(int *)(plVar9 + 1) = (int)plVar9[1] + 1;
                      UNLOCK();
                    }
                    *puVar6 = plVar7;
                    puVar6[1] = plVar9;
                    *(longlong *)(lVar5 + 0x30) = *(longlong *)(lVar5 + 0x30) + 0x10;
                  }
                }
                plVar7 = local_b0;
                if (local_b0 != (longlong *)0x0) {
                  LOCK();
                  plVar8 = local_b0 + 1;
                  lVar5 = *plVar8;
                  *(int *)plVar8 = (int)*plVar8 + -1;
                  UNLOCK();
                  if ((int)lVar5 == 1) {
                    (**(code **)*local_b0)(local_b0);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar7 + 0xc);
                    iVar3 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    if (iVar3 == 1) {
                      (**(code **)(*plVar7 + 8))(plVar7);
                    }
                  }
                }
                if (plVar9 != (longlong *)0x0) {
                  LOCK();
                  plVar7 = plVar9 + 1;
                  lVar5 = *plVar7;
                  *(int *)plVar7 = (int)*plVar7 + -1;
                  UNLOCK();
                  if ((int)lVar5 == 1) {
                    (**(code **)*plVar9)(plVar9);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar9 + 0xc);
                    iVar3 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    if (iVar3 == 1) {
                      (**(code **)(*plVar9 + 8))(plVar9);
                    }
                  }
                }
                if (*(int *)(lVar11 + 0x2c) != 2) {
                  FUN_1400c73c0(param_1,&local_60,2);
                  plVar12 = plStack_58;
                }
                FUN_1400c7260(param_1,plVar10,9);
                lVar11 = local_d8;
                plVar9 = *(longlong **)(*plVar10 + 0x58);
                plVar7 = *(longlong **)(*plVar10 + 0x60);
                if (plVar9 != plVar7) {
                  do {
                    local_88 = (longlong *)0x0;
                    uStack_80 = (longlong *)0x0;
                    FUN_1400ad070(param_1 + 0x218,&local_88,*(undefined4 *)(*plVar9 + 0x20));
                    plVar10 = local_88;
                    FUN_1400eff70(local_88,plVar9);
                    *(undefined4 *)(*plVar9 + 0x24) = 9;
                    if (*(int *)(*plVar9 + 0x28) == 4) {
                      *(undefined4 *)(*plVar9 + 0x28) = 3;
                    }
                    FUN_1400f00e0(plVar10,plVar9);
                    plVar8 = uStack_80;
                    lVar5 = *(longlong *)(lVar11 + 400);
                    if (uStack_80 != (longlong *)0x0) {
                      LOCK();
                      *(int *)(uStack_80 + 1) = (int)uStack_80[1] + 1;
                      UNLOCK();
                    }
                    local_a8 = (undefined4)local_88;
                    uStack_a4 = local_88._4_4_;
                    uStack_a0 = (undefined4)uStack_80;
                    uStack_9c = uStack_80._4_4_;
                    if (((plVar10 != (longlong *)0x0) && (0 < *(int *)(lVar5 + 0x10))) &&
                       ((char)plVar10[1] == '\0')) {
                      *(undefined1 *)(plVar10 + 1) = 1;
                      puVar6 = *(undefined8 **)(lVar5 + 0x30);
                      if (puVar6 == *(undefined8 **)(lVar5 + 0x38)) {
                        FUN_140020c00(lVar5 + 0x28,puVar6,&local_a8);
                      }
                      else {
                        *puVar6 = 0;
                        puVar6[1] = 0;
                        if (uStack_80 != (longlong *)0x0) {
                          LOCK();
                          *(int *)(uStack_80 + 1) = (int)uStack_80[1] + 1;
                          UNLOCK();
                        }
                        *puVar6 = plVar10;
                        puVar6[1] = uStack_80;
                        *(longlong *)(lVar5 + 0x30) = *(longlong *)(lVar5 + 0x30) + 0x10;
                      }
                    }
                    plVar10 = (longlong *)CONCAT44(uStack_9c,uStack_a0);
                    if (plVar10 != (longlong *)0x0) {
                      LOCK();
                      plVar2 = plVar10 + 1;
                      lVar5 = *plVar2;
                      *(int *)plVar2 = (int)*plVar2 + -1;
                      UNLOCK();
                      if ((int)lVar5 == 1) {
                        (**(code **)*plVar10)(plVar10);
                        LOCK();
                        piVar1 = (int *)((longlong)plVar10 + 0xc);
                        iVar3 = *piVar1;
                        *piVar1 = *piVar1 + -1;
                        UNLOCK();
                        if (iVar3 == 1) {
                          (**(code **)(*plVar10 + 8))(plVar10);
                        }
                      }
                    }
                    if (plVar8 != (longlong *)0x0) {
                      LOCK();
                      plVar10 = plVar8 + 1;
                      lVar5 = *plVar10;
                      *(int *)plVar10 = (int)*plVar10 + -1;
                      UNLOCK();
                      if ((int)lVar5 == 1) {
                        (**(code **)*plVar8)(plVar8);
                        LOCK();
                        piVar1 = (int *)((longlong)plVar8 + 0xc);
                        iVar3 = *piVar1;
                        *piVar1 = *piVar1 + -1;
                        UNLOCK();
                        if (iVar3 == 1) {
                          (**(code **)(*plVar8 + 8))(plVar8);
                        }
                      }
                    }
                    plVar9 = plVar9 + 2;
                  } while (plVar9 != plVar7);
                  param_1 = local_d8;
                  plVar10 = local_e0;
                }
                if (plVar10[1] != 0) {
                  LOCK();
                  piVar1 = (int *)(plVar10[1] + 8);
                  *piVar1 = *piVar1 + 1;
                  UNLOCK();
                }
                plVar9 = (longlong *)plVar10[1];
                for (plVar7 = local_78; (plVar7 != plStack_70 && (*plVar7 != *plVar10));
                    plVar7 = plVar7 + 2) {
                }
                if (plVar9 != (longlong *)0x0) {
                  LOCK();
                  plVar8 = plVar9 + 1;
                  lVar11 = *plVar8;
                  *(int *)plVar8 = (int)*plVar8 + -1;
                  UNLOCK();
                  if ((int)lVar11 == 1) {
                    (**(code **)*plVar9)(plVar9);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar9 + 0xc);
                    iVar3 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    if (iVar3 == 1) {
                      (**(code **)(*plVar9 + 8))(plVar9);
                    }
                  }
                }
                FUN_14004d050(plVar7 + 2,plStack_70,plVar7);
                FUN_1400206a0(plStack_70 + -2);
                plStack_70 = plStack_70 + -2;
                if (plStack_48 == local_40) {
                  FUN_1400207a0(&local_50,plStack_48,plVar10);
                }
                else {
                  *plStack_48 = 0;
                  plStack_48[1] = 0;
                  if (plVar10[1] != 0) {
                    LOCK();
                    piVar1 = (int *)(plVar10[1] + 8);
                    *piVar1 = *piVar1 + 1;
                    UNLOCK();
                  }
                  *plStack_48 = *plVar10;
                  plStack_48[1] = plVar10[1];
                  plStack_48 = plStack_48 + 2;
                }
                plVar9 = local_d0;
              }
            }
          }
        }
        else {
          if (uVar4 - 5 < 2) {
            lVar11 = *(longlong *)(*(longlong *)(lVar11 + 0x60) + -0x10);
            for (plVar10 = *(longlong **)(lVar11 + 0x58); plVar10 != *(longlong **)(lVar11 + 0x60);
                plVar10 = plVar10 + 2) {
              if (*(int *)(*plVar10 + 0x24) == 7) {
                if (plVar10[1] != 0) {
                  LOCK();
                  piVar1 = (int *)(plVar10[1] + 8);
                  *piVar1 = *piVar1 + 1;
                  UNLOCK();
                }
                plVar12 = (longlong *)plVar10[1];
                lVar11 = *plVar10;
                goto LAB_1400cc67c;
              }
            }
            goto LAB_1400cc676;
          }
          plVar12 = (longlong *)0x0;
        }
LAB_1400ccd69:
        plVar10 = local_e8;
        if (plVar12 != (longlong *)0x0) {
          LOCK();
          plVar7 = plVar12 + 1;
          lVar11 = *plVar7;
          *(int *)plVar7 = (int)*plVar7 + -1;
          UNLOCK();
          if ((int)lVar11 == 1) {
            (**(code **)*plVar12)(plVar12);
            LOCK();
            piVar1 = (int *)((longlong)plVar12 + 0xc);
            iVar3 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar3 == 1) {
              (**(code **)(*plVar12 + 8))(plVar12);
            }
          }
        }
      }
      local_e8 = plVar10 + 2;
    } while (local_e8 != plVar9);
  }
  FUN_1401643b8(param_1,0,0x7005,0);
  FUN_140048f50(*(undefined8 *)(param_1 + 0x180),&local_50);
  FUN_1400201d0(&local_50);
  FUN_1400201d0(&local_78);
  return 1;
LAB_1400cc840:
  plVar10 = plVar10 + 2;
  local_e0 = plVar10;
  if (plVar10 == plStack_70) goto LAB_1400ccd69;
  goto LAB_1400cc700;
}


=== FUN_1400cd680 1400cd680

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400cd680(longlong param_1,undefined8 *param_2)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  ulonglong uVar6;
  longlong lVar7;
  longlong *plVar8;
  longlong *plVar9;
  undefined8 *puVar10;
  ulonglong uVar11;
  ulonglong uVar12;
  longlong *plVar13;
  undefined1 auStack_108 [32];
  int local_e8;
  ulonglong local_e0;
  ulonglong local_d8;
  longlong local_d0;
  longlong *local_c8;
  longlong *local_c0;
  longlong *local_b8;
  longlong *local_b0;
  longlong *local_a8;
  longlong *local_a0;
  longlong *local_98;
  longlong *plStack_90;
  longlong *local_88;
  longlong *local_80;
  longlong *plStack_78;
  longlong *local_70;
  longlong *plStack_68;
  undefined8 local_60;
  longlong *plStack_58;
  longlong *local_50;
  longlong local_48;
  longlong *plStack_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_108;
  local_98 = (longlong *)0x0;
  plStack_90 = (longlong *)0x0;
  local_88 = (longlong *)0x0;
  plVar8 = (longlong *)param_2[1];
  plVar5 = (longlong *)0x0;
  local_d0 = param_1;
  plVar9 = local_98;
  for (plVar13 = (longlong *)*param_2; local_98 = plVar9, plVar13 != plVar8; plVar13 = plVar13 + 2)
  {
    lVar7 = *plVar13;
    if ((((*(longlong *)(lVar7 + 0x78) == 0) || (*(int *)(*(longlong *)(lVar7 + 0x78) + 8) == 0)) &&
        (*(int *)(lVar7 + 0x24) == 10)) &&
       ((*(int *)(lVar7 + 0x28) == 1 &&
        (*(longlong *)(lVar7 + 0x60) - *(longlong *)(lVar7 + 0x58) >> 4 != 0)))) {
      if (plVar5 == local_88) {
        FUN_1400207a0(&local_98,plVar5,plVar13);
        plVar5 = plStack_90;
      }
      else {
        *plVar5 = 0;
        plVar5[1] = 0;
        if (plVar13[1] != 0) {
          LOCK();
          piVar1 = (int *)(plVar13[1] + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        *plVar5 = *plVar13;
        plVar5[1] = plVar13[1];
        plStack_90 = plStack_90 + 2;
        plVar5 = plStack_90;
      }
    }
    plVar9 = local_98;
  }
LAB_1400cd771:
  local_e8 = 0;
  local_e0 = 0;
  if ((longlong)plVar5 - (longlong)plVar9 >> 4 != 0) {
LAB_1400cd792:
    plVar8 = plVar9 + local_e0 * 2;
    lVar7 = *plVar8;
    uVar6 = local_e0;
    if (*(longlong *)(lVar7 + 0x78) == 0) {
LAB_1400cd7b3:
      lVar4 = *(longlong *)(lVar7 + 0x60);
      if (*(longlong *)(lVar7 + 0x58) == lVar4) goto LAB_1400cd891;
      if (*(longlong *)(lVar4 + -8) != 0) {
        LOCK();
        piVar1 = (int *)(*(longlong *)(lVar4 + -8) + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
        plVar9 = local_98;
        plVar5 = plStack_90;
      }
      local_48 = *(longlong *)(lVar4 + -0x10);
      plStack_40 = *(longlong **)(lVar4 + -8);
      local_d8 = 0;
      uVar11 = (longlong)plVar5 - (longlong)plVar9 >> 4;
      if (uVar11 != 0) {
        plVar13 = plVar9;
LAB_1400cd806:
        uVar12 = local_d8;
        lVar7 = *plVar13;
        if ((((lVar7 == 0) || (*plVar8 == lVar7)) ||
            ((*(int *)(lVar7 + 0x4c) != *(int *)(local_48 + 0x4c) ||
             (((*(int *)(lVar7 + 0x38) != *(int *)(local_48 + 0x38) ||
               (*(int *)(lVar7 + 0x3c) != *(int *)(local_48 + 0x3c))) ||
              (*(int *)(lVar7 + 0x40) != *(int *)(local_48 + 0x40))))))) ||
           (*(int *)(lVar7 + 0x50) != *(int *)(local_48 + 0x50))) goto LAB_1400cd840;
        local_70 = (longlong *)FUN_1400f3188(0x40);
        if (local_70 == (longlong *)0x0) {
          plVar5 = (longlong *)0x0;
        }
        else {
          *local_70 = 0;
          local_70[1] = 0;
          *(undefined4 *)(local_70 + 1) = 1;
          *(undefined4 *)((longlong)local_70 + 0xc) = 1;
          *local_70 = (longlong)std::_Ref_count_obj2<UndoActionNoteDelete>::vftable;
          local_70[2] = 0;
          local_70[3] = 0;
          local_70[4] = 0;
          local_70[5] = 0;
          local_70[6] = 0;
          local_70[7] = 0;
          *(undefined1 *)(local_70 + 3) = 0;
          local_70[4] = 0;
          local_70[5] = 0;
          local_70[6] = 0;
          local_70[7] = 0;
          local_70[2] = (longlong)UndoActionNoteDelete::vftable;
          plVar5 = local_70;
        }
        plVar9 = plVar5 + 2;
        local_80 = plVar9;
        plStack_78 = plVar5;
        FUN_1400f01f0(plVar9,plVar13);
        lVar7 = *(longlong *)(param_1 + 400);
        if (plVar5 != (longlong *)0x0) {
          LOCK();
          *(int *)(plVar5 + 1) = (int)plVar5[1] + 1;
          UNLOCK();
        }
        local_c8 = plVar9;
        local_c0 = plVar5;
        if (((plVar9 != (longlong *)0x0) && (0 < *(int *)(lVar7 + 0x10))) &&
           ((char)plVar5[3] == '\0')) {
          *(undefined1 *)(plVar5 + 3) = 1;
          puVar10 = *(undefined8 **)(lVar7 + 0x30);
          if (puVar10 == *(undefined8 **)(lVar7 + 0x38)) {
            FUN_140020c00(lVar7 + 0x28,puVar10,&local_c8);
          }
          else {
            *puVar10 = 0;
            puVar10[1] = 0;
            if (plVar5 != (longlong *)0x0) {
              LOCK();
              *(int *)(plVar5 + 1) = (int)plVar5[1] + 1;
              UNLOCK();
            }
            *puVar10 = plVar9;
            puVar10[1] = plVar5;
            *(longlong *)(lVar7 + 0x30) = *(longlong *)(lVar7 + 0x30) + 0x10;
          }
        }
        plVar9 = local_c0;
        if (local_c0 != (longlong *)0x0) {
          LOCK();
          plVar2 = local_c0 + 1;
          lVar7 = *plVar2;
          *(int *)plVar2 = (int)*plVar2 + -1;
          UNLOCK();
          if ((int)lVar7 == 1) {
            (**(code **)*local_c0)(local_c0);
            LOCK();
            piVar1 = (int *)((longlong)plVar9 + 0xc);
            iVar3 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar3 == 1) {
              (**(code **)(*plVar9 + 8))(plVar9);
            }
          }
        }
        FUN_140047f70(*(undefined8 *)(param_1 + 0x180),plVar13);
        if (plVar5 != (longlong *)0x0) {
          LOCK();
          plVar9 = plVar5 + 1;
          lVar7 = *plVar9;
          *(int *)plVar9 = (int)*plVar9 + -1;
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
        FUN_1400c7520(param_1,&local_48,3);
        lVar7 = *plVar13;
        if (*(longlong *)(lVar7 + 0x58) != *(longlong *)(lVar7 + 0x60)) {
          do {
            puVar10 = *(undefined8 **)(lVar7 + 0x58);
            if (puVar10[1] != 0) {
              LOCK();
              piVar1 = (int *)(puVar10[1] + 8);
              *piVar1 = *piVar1 + 1;
              UNLOCK();
            }
            local_80 = (longlong *)*puVar10;
            plStack_78 = (longlong *)puVar10[1];
            plVar5 = (longlong *)FUN_1400f3188(0x40);
            if (plVar5 == (longlong *)0x0) {
              plVar5 = (longlong *)0x0;
            }
            else {
              *plVar5 = 0;
              plVar5[1] = 0;
              *(undefined4 *)(plVar5 + 1) = 1;
              *(undefined4 *)((longlong)plVar5 + 0xc) = 1;
              *plVar5 = (longlong)std::_Ref_count_obj2<UndoActionNoteDelete>::vftable;
              plVar5[2] = 0;
              plVar5[3] = 0;
              plVar5[4] = 0;
              plVar5[5] = 0;
              plVar5[6] = 0;
              plVar5[7] = 0;
              *(undefined1 *)(plVar5 + 3) = 0;
              plVar5[4] = 0;
              plVar5[5] = 0;
              plVar5[6] = 0;
              plVar5[7] = 0;
              plVar5[2] = (longlong)UndoActionNoteDelete::vftable;
            }
            plVar9 = plVar5 + 2;
            local_70 = plVar9;
            plStack_68 = plVar5;
            FUN_1400f01f0(plVar9,&local_80);
            lVar7 = *(longlong *)(param_1 + 400);
            if (plVar5 != (longlong *)0x0) {
              LOCK();
              *(int *)(plVar5 + 1) = (int)plVar5[1] + 1;
              UNLOCK();
            }
            local_b8 = plVar9;
            local_b0 = plVar5;
            if (((plVar9 != (longlong *)0x0) && (0 < *(int *)(lVar7 + 0x10))) &&
               ((char)plVar5[3] == '\0')) {
              *(undefined1 *)(plVar5 + 3) = 1;
              puVar10 = *(undefined8 **)(lVar7 + 0x30);
              if (puVar10 == *(undefined8 **)(lVar7 + 0x38)) {
                FUN_140020c00(lVar7 + 0x28,puVar10,&local_b8);
              }
              else {
                *puVar10 = 0;
                puVar10[1] = 0;
                if (plVar5 != (longlong *)0x0) {
                  LOCK();
                  *(int *)(plVar5 + 1) = (int)plVar5[1] + 1;
                  UNLOCK();
                }
                *puVar10 = plVar9;
                puVar10[1] = plVar5;
                *(longlong *)(lVar7 + 0x30) = *(longlong *)(lVar7 + 0x30) + 0x10;
              }
            }
            plVar9 = local_b0;
            if (local_b0 != (longlong *)0x0) {
              LOCK();
              plVar2 = local_b0 + 1;
              lVar7 = *plVar2;
              *(int *)plVar2 = (int)*plVar2 + -1;
              UNLOCK();
              if ((int)lVar7 == 1) {
                (**(code **)*local_b0)(local_b0);
                LOCK();
                piVar1 = (int *)((longlong)plVar9 + 0xc);
                iVar3 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar3 == 1) {
                  (**(code **)(*plVar9 + 8))(plVar9);
                }
              }
            }
            plVar9 = plStack_78;
            lVar7 = *plVar13;
            if (plStack_78 != (longlong *)0x0) {
              LOCK();
              *(int *)(plStack_78 + 1) = (int)plStack_78[1] + 1;
              UNLOCK();
            }
            for (puVar10 = *(undefined8 **)(lVar7 + 0x58);
                (puVar10 != *(undefined8 **)(lVar7 + 0x60) && ((longlong *)*puVar10 != local_80));
                puVar10 = puVar10 + 2) {
            }
            if (plStack_78 != (longlong *)0x0) {
              LOCK();
              plVar2 = plStack_78 + 1;
              lVar4 = *plVar2;
              *(int *)plVar2 = (int)*plVar2 + -1;
              UNLOCK();
              if ((int)lVar4 == 1) {
                (**(code **)*plStack_78)(plStack_78);
                LOCK();
                piVar1 = (int *)((longlong)plVar9 + 0xc);
                iVar3 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar3 == 1) {
                  (**(code **)(*plVar9 + 8))(plVar9);
                }
              }
            }
            if (puVar10 != *(undefined8 **)(lVar7 + 0x60)) {
              FUN_14004d050(puVar10 + 2,*(undefined8 **)(lVar7 + 0x60),puVar10);
              FUN_1400206a0(*(longlong *)(lVar7 + 0x60) + -0x10);
              *(longlong *)(lVar7 + 0x60) = *(longlong *)(lVar7 + 0x60) + -0x10;
            }
            if (plVar5 != (longlong *)0x0) {
              LOCK();
              plVar9 = plVar5 + 1;
              lVar7 = *plVar9;
              *(int *)plVar9 = (int)*plVar9 + -1;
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
            FUN_140047610(*plVar8,&local_80);
            plVar5 = (longlong *)FUN_1400f3188(0x40);
            if (plVar5 == (longlong *)0x0) {
              plVar5 = (longlong *)0x0;
            }
            else {
              *plVar5 = 0;
              plVar5[1] = 0;
              *(undefined4 *)(plVar5 + 1) = 1;
              *(undefined4 *)((longlong)plVar5 + 0xc) = 1;
              *plVar5 = (longlong)std::_Ref_count_obj2<UndoActionNoteInsert>::vftable;
              plVar5[2] = 0;
              plVar5[3] = 0;
              plVar5[4] = 0;
              plVar5[5] = 0;
              plVar5[6] = 0;
              plVar5[7] = 0;
              *(undefined1 *)(plVar5 + 3) = 0;
              plVar5[2] = (longlong)UndoActionNoteInsert::vftable;
              plVar5[4] = 0;
              plVar5[5] = 0;
              plVar5[6] = 0;
              plVar5[7] = 0;
            }
            plVar9 = plVar5 + 2;
            local_70 = plVar9;
            plStack_68 = plVar5;
            FUN_1400f01f0(plVar9,&local_80);
            param_1 = local_d0;
            lVar7 = *(longlong *)(local_d0 + 400);
            if (plVar5 != (longlong *)0x0) {
              LOCK();
              *(int *)(plVar5 + 1) = (int)plVar5[1] + 1;
              UNLOCK();
            }
            local_a8 = plVar9;
            local_a0 = plVar5;
            if (((plVar9 != (longlong *)0x0) && (0 < *(int *)(lVar7 + 0x10))) &&
               ((char)plVar5[3] == '\0')) {
              *(undefined1 *)(plVar5 + 3) = 1;
              puVar10 = *(undefined8 **)(lVar7 + 0x30);
              if (puVar10 == *(undefined8 **)(lVar7 + 0x38)) {
                FUN_140020c00(lVar7 + 0x28,puVar10,&local_a8);
              }
              else {
                *puVar10 = 0;
                puVar10[1] = 0;
                if (plVar5 != (longlong *)0x0) {
                  LOCK();
                  *(int *)(plVar5 + 1) = (int)plVar5[1] + 1;
                  UNLOCK();
                }
                *puVar10 = plVar9;
                puVar10[1] = plVar5;
                *(longlong *)(lVar7 + 0x30) = *(longlong *)(lVar7 + 0x30) + 0x10;
              }
            }
            plVar9 = local_a0;
            if (local_a0 != (longlong *)0x0) {
              LOCK();
              plVar2 = local_a0 + 1;
              lVar7 = *plVar2;
              *(int *)plVar2 = (int)*plVar2 + -1;
              UNLOCK();
              if ((int)lVar7 == 1) {
                (**(code **)*local_a0)(local_a0);
                LOCK();
                piVar1 = (int *)((longlong)plVar9 + 0xc);
                iVar3 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar3 == 1) {
                  (**(code **)(*plVar9 + 8))(plVar9);
                }
              }
            }
            if (plVar5 != (longlong *)0x0) {
              LOCK();
              plVar9 = plVar5 + 1;
              lVar7 = *plVar9;
              *(int *)plVar9 = (int)*plVar9 + -1;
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
            plVar5 = plStack_78;
            if (plStack_78 != (longlong *)0x0) {
              LOCK();
              plVar9 = plStack_78 + 1;
              lVar7 = *plVar9;
              *(int *)plVar9 = (int)*plVar9 + -1;
              UNLOCK();
              if ((int)lVar7 == 1) {
                (**(code **)*plStack_78)(plStack_78);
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
            lVar7 = *plVar13;
          } while (*(longlong *)(lVar7 + 0x58) != *(longlong *)(lVar7 + 0x60));
          uVar12 = local_d8;
        }
        FUN_14004d050(local_98 + uVar12 * 2 + 2,plStack_90);
        FUN_1400206a0(plStack_90 + -2);
        plVar5 = plStack_90 + -2;
        local_e8 = local_e8 + 1;
        uVar6 = local_e0 - 1;
        if (local_e0 < uVar12) {
          uVar6 = local_e0;
        }
        plVar9 = local_98;
        plStack_90 = plVar5;
      }
      goto LAB_1400cd855;
    }
    if (*(int *)(*(longlong *)(lVar7 + 0x78) + 8) == 0) goto LAB_1400cd7b3;
    goto LAB_1400cd891;
  }
  goto LAB_1400cd8b7;
LAB_1400cd840:
  local_d8 = local_d8 + 1;
  plVar13 = plVar13 + 2;
  if (uVar11 <= local_d8) goto code_r0x0001400cd850;
  goto LAB_1400cd806;
code_r0x0001400cd850:
LAB_1400cd855:
  plVar8 = plStack_40;
  if (plStack_40 != (longlong *)0x0) {
    LOCK();
    plVar13 = plStack_40 + 1;
    lVar7 = *plVar13;
    *(int *)plVar13 = (int)*plVar13 + -1;
    UNLOCK();
    if ((int)lVar7 == 1) {
      (**(code **)*plStack_40)(plStack_40);
      LOCK();
      piVar1 = (int *)((longlong)plVar8 + 0xc);
      iVar3 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar8 + 8))(plVar8);
      }
    }
    plVar9 = local_98;
    plVar5 = plStack_90;
  }
LAB_1400cd891:
  local_e0 = uVar6 + 1;
  if ((ulonglong)((longlong)plVar5 - (longlong)plVar9 >> 4) <= local_e0) goto code_r0x0001400cd8ac;
  goto LAB_1400cd792;
code_r0x0001400cd8ac:
  if (local_e8 == 0) {
LAB_1400cd8b7:
    local_60 = 0;
    plStack_58 = (longlong *)0x0;
    local_50 = (longlong *)0x0;
    if (plVar9 != plVar5) {
      plVar8 = (longlong *)0x0;
      do {
        if (*plVar9 != 0) {
          if (plVar8 == local_50) {
            FUN_1400207a0(&local_60,plVar8,plVar9);
            plVar8 = plStack_58;
          }
          else {
            *plVar8 = 0;
            plVar8[1] = 0;
            if (plVar9[1] != 0) {
              LOCK();
              piVar1 = (int *)(plVar9[1] + 8);
              *piVar1 = *piVar1 + 1;
              UNLOCK();
            }
            *plVar8 = *plVar9;
            plVar8[1] = plVar9[1];
            plStack_58 = plStack_58 + 2;
            plVar8 = plStack_58;
          }
        }
        plVar9 = plVar9 + 2;
      } while (plVar9 != plVar5);
    }
    FUN_1401643b8(param_1,0,0x7005,0);
    FUN_140048f50(*(undefined8 *)(param_1 + 0x180),&local_60);
    FUN_1400201d0(&local_60);
    FUN_1400201d0(&local_98);
    return 1;
  }
  goto LAB_1400cd771;
}


=== FUN_1400cce30 1400cce30

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

ulonglong FUN_1400cce30(longlong param_1,int param_2)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong lVar4;
  longlong lVar5;
  undefined8 *puVar6;
  int iVar7;
  longlong *plVar8;
  longlong *plVar9;
  ulonglong uVar10;
  longlong *plVar11;
  longlong *plVar12;
  longlong *plVar13;
  bool bVar14;
  undefined1 auStack_d8 [32];
  int local_b8;
  longlong *local_b0;
  longlong *local_a8;
  longlong *local_a0;
  longlong *local_98;
  longlong *local_90;
  longlong *local_88;
  undefined4 local_78;
  undefined4 uStack_74;
  undefined4 uStack_70;
  undefined4 uStack_6c;
  longlong local_68;
  longlong *plStack_60;
  undefined8 local_58;
  undefined8 uStack_50;
  undefined8 local_48;
  undefined8 uStack_40;
  undefined8 local_38;
  ulonglong local_30;
  
  local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_d8;
  local_48 = 0;
  uStack_40 = 0;
  local_38 = 0;
  local_b0 = *(longlong **)(*(longlong *)(param_1 + 0x180) + 0x328);
  local_a8 = *(longlong **)(*(longlong *)(param_1 + 0x180) + 0x330);
  local_b8 = param_2;
  if (local_b0 == local_a8) {
LAB_1400cd61f:
    FUN_1401643b8(param_1,0,0x7005,0);
    FUN_140048f50(*(undefined8 *)(param_1 + 0x180),&local_48);
    uVar10 = FUN_1400201d0(&local_48);
    return uVar10 & 0xffffffffffffff00;
  }
LAB_1400cceb0:
  plVar9 = (longlong *)0x0;
  local_68 = 0;
  plStack_60 = (longlong *)0x0;
  lVar4 = *local_b0;
  if ((*(int *)(lVar4 + 0x24) - 5U < 2) &&
     (lVar5 = *(longlong *)(lVar4 + 0x60), lVar5 - *(longlong *)(lVar4 + 0x58) >> 4 != 0)) {
    plVar8 = *(longlong **)(*(longlong *)(lVar5 + -0x10) + 0x60);
    plVar12 = *(longlong **)(*(longlong *)(lVar5 + -0x10) + 0x58);
    if (plVar12 != plVar8) {
      plVar11 = plVar12;
      do {
        if (*(int *)(*plVar11 + 0x24) == 7) {
          plVar8 = *(longlong **)(*plVar12 + 0x60);
          plVar12 = *(longlong **)(*plVar12 + 0x58);
          if (plVar12 != plVar8) goto LAB_1400ccf93;
          break;
        }
        plVar11 = plVar11 + 2;
      } while (plVar11 != plVar8);
    }
  }
  goto LAB_1400ccf06;
  while (plVar12 = plVar12 + 2, plVar12 != plVar8) {
LAB_1400ccf93:
    if ((*(int *)(*plVar12 + 0x24) == 9) && (*(int *)(*plVar12 + 0x28) == 1)) break;
  }
  if (plVar12 == plVar8) {
LAB_1400ccf06:
    if (*(int *)(lVar4 + 0x24) - 1U < 4) {
      plVar8 = *(longlong **)(lVar4 + 0x58);
      if (plVar8 != *(longlong **)(lVar4 + 0x60)) {
        plVar12 = plVar8;
LAB_1400ccf20:
        if (*(int *)(*plVar12 + 0x24) != 7) goto code_r0x0001400ccf2d;
        plVar12 = *(longlong **)(*plVar8 + 0x60);
        plVar8 = *(longlong **)(*plVar8 + 0x58);
        for (plVar11 = plVar8;
            (plVar11 != plVar12 &&
            ((*(int *)(*plVar11 + 0x24) != 9 || (*(int *)(*plVar11 + 0x28) != 1))));
            plVar11 = plVar11 + 2) {
        }
        if (plVar11 != plVar12) goto LAB_1400cd001;
      }
    }
  }
  else {
    plVar8 = *(longlong **)(**(longlong **)(*(longlong *)(lVar5 + -0x10) + 0x58) + 0x58);
LAB_1400cd001:
    if (plVar8[1] != 0) {
      LOCK();
      piVar1 = (int *)(plVar8[1] + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_68 = *plVar8;
    plStack_60 = (longlong *)plVar8[1];
    if ((local_68 != 0) && (*(int *)(local_68 + 0x4c) == param_2)) {
      plVar8 = (longlong *)FUN_1400f3188(0x40);
      if (plVar8 == (longlong *)0x0) {
        plVar8 = plVar9;
      }
      else {
        *plVar8 = 0;
        plVar8[1] = 0;
        *(undefined4 *)(plVar8 + 1) = 1;
        *(undefined4 *)((longlong)plVar8 + 0xc) = 1;
        *plVar8 = (longlong)std::_Ref_count_obj2<UndoActionNoteDelete>::vftable;
        plVar8[2] = 0;
        plVar8[3] = 0;
        plVar8[4] = 0;
        plVar8[5] = 0;
        plVar8[6] = 0;
        plVar8[7] = 0;
        *(undefined1 *)(plVar8 + 3) = 0;
        plVar8[4] = 0;
        plVar8[5] = 0;
        plVar8[6] = 0;
        plVar8[7] = 0;
        plVar8[2] = (longlong)UndoActionNoteDelete::vftable;
      }
      plVar12 = plVar8 + 2;
      local_58 = plVar12;
      uStack_50 = plVar8;
      FUN_1400f01f0(plVar12,&local_68);
      lVar4 = *(longlong *)(param_1 + 400);
      if (plVar8 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
        UNLOCK();
      }
      local_a0 = plVar12;
      local_98 = plVar8;
      if (((plVar12 != (longlong *)0x0) && (0 < *(int *)(lVar4 + 0x10))) &&
         ((char)plVar8[3] == '\0')) {
        *(undefined1 *)(plVar8 + 3) = 1;
        puVar6 = *(undefined8 **)(lVar4 + 0x30);
        if (puVar6 == *(undefined8 **)(lVar4 + 0x38)) {
          FUN_140020c00(lVar4 + 0x28,puVar6,&local_a0);
        }
        else {
          *puVar6 = 0;
          puVar6[1] = 0;
          if (plVar8 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
            UNLOCK();
          }
          *puVar6 = plVar12;
          puVar6[1] = plVar8;
          *(longlong *)(lVar4 + 0x30) = *(longlong *)(lVar4 + 0x30) + 0x10;
        }
      }
      plVar12 = local_98;
      if (local_98 != (longlong *)0x0) {
        LOCK();
        plVar11 = local_98 + 1;
        lVar4 = *plVar11;
        *(int *)plVar11 = (int)*plVar11 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*local_98)(local_98);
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
      plVar11 = plStack_60;
      lVar5 = local_68;
      plVar12 = (longlong *)0x0;
      lVar4 = *(longlong *)(local_68 + 0x78);
      if (lVar4 != 0) {
        iVar7 = *(int *)(lVar4 + 8);
        do {
          if (iVar7 == 0) goto LAB_1400cd178;
          LOCK();
          iVar3 = *(int *)(lVar4 + 8);
          bVar14 = iVar7 == iVar3;
          if (bVar14) {
            *(int *)(lVar4 + 8) = iVar7 + 1;
          }
          else {
            iVar7 = iVar3;
          }
          UNLOCK();
        } while (!bVar14);
        plVar9 = *(longlong **)(local_68 + 0x70);
        plVar12 = *(longlong **)(local_68 + 0x78);
      }
LAB_1400cd178:
      if (plStack_60 != (longlong *)0x0) {
        LOCK();
        *(int *)(plStack_60 + 1) = (int)plStack_60[1] + 1;
        UNLOCK();
      }
      for (plVar13 = (longlong *)plVar9[0xb];
          (plVar13 != (longlong *)plVar9[0xc] && (*plVar13 != local_68)); plVar13 = plVar13 + 2) {
      }
      if (plStack_60 != (longlong *)0x0) {
        LOCK();
        plVar2 = plStack_60 + 1;
        lVar4 = *plVar2;
        *(int *)plVar2 = (int)*plVar2 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*plStack_60)(plStack_60);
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
      if (plVar13 != (longlong *)plVar9[0xc]) {
        FUN_14004d050(plVar13 + 2,(longlong *)plVar9[0xc],plVar13);
        FUN_1400206a0(plVar9[0xc] + -0x10);
        plVar9[0xc] = plVar9[0xc] + -0x10;
        if (plVar11 != (longlong *)0x0) {
          LOCK();
          *(int *)(plVar11 + 1) = (int)plVar11[1] + 1;
          UNLOCK();
          if (plVar11 != (longlong *)0x0) {
            LOCK();
            plVar9 = plVar11 + 1;
            lVar4 = *plVar9;
            *(int *)plVar9 = (int)*plVar9 + -1;
            UNLOCK();
            if ((int)lVar4 == 1) {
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
        }
      }
      if (plVar12 != (longlong *)0x0) {
        LOCK();
        plVar9 = plVar12 + 1;
        lVar4 = *plVar9;
        *(int *)plVar9 = (int)*plVar9 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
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
      lVar4 = *(longlong *)(param_1 + 0x180);
      *(undefined8 *)(lVar5 + 0x70) = 0;
      plVar9 = *(longlong **)(lVar5 + 0x78);
      *(undefined8 *)(lVar5 + 0x78) = 0;
      if (plVar9 != (longlong *)0x0) {
        LOCK();
        piVar1 = (int *)((longlong)plVar9 + 0xc);
        iVar7 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar7 == 1) {
          (**(code **)(*plVar9 + 8))();
        }
      }
      plVar9 = *(longlong **)(lVar4 + 0x330);
      if (plVar9 == *(longlong **)(lVar4 + 0x338)) {
        FUN_1400207a0(lVar4 + 0x328,plVar9,&local_68);
      }
      else {
        *plVar9 = 0;
        plVar9[1] = 0;
        if (plVar11 != (longlong *)0x0) {
          LOCK();
          *(int *)(plVar11 + 1) = (int)plVar11[1] + 1;
          UNLOCK();
        }
        *plVar9 = lVar5;
        plVar9[1] = (longlong)plVar11;
        *(longlong *)(lVar4 + 0x330) = *(longlong *)(lVar4 + 0x330) + 0x10;
      }
      plVar9 = (longlong *)FUN_1400f3188(0x40);
      if (plVar9 == (longlong *)0x0) {
        plVar9 = (longlong *)0x0;
      }
      else {
        *plVar9 = 0;
        plVar9[1] = 0;
        *(undefined4 *)(plVar9 + 1) = 1;
        *(undefined4 *)((longlong)plVar9 + 0xc) = 1;
        *plVar9 = (longlong)std::_Ref_count_obj2<UndoActionNoteInsert>::vftable;
        plVar9[2] = 0;
        plVar9[3] = 0;
        plVar9[4] = 0;
        plVar9[5] = 0;
        plVar9[6] = 0;
        plVar9[7] = 0;
        *(undefined1 *)(plVar9 + 3) = 0;
        plVar9[2] = (longlong)UndoActionNoteInsert::vftable;
        plVar9[4] = 0;
        plVar9[5] = 0;
        plVar9[6] = 0;
        plVar9[7] = 0;
      }
      plVar8 = plVar9 + 2;
      local_58 = plVar8;
      uStack_50 = plVar9;
      FUN_1400f01f0(plVar8,&local_68);
      lVar4 = *(longlong *)(param_1 + 400);
      if (plVar9 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar9 + 1) = (int)plVar9[1] + 1;
        UNLOCK();
      }
      local_90 = plVar8;
      local_88 = plVar9;
      if (((plVar8 != (longlong *)0x0) && (0 < *(int *)(lVar4 + 0x10))) && ((char)plVar9[3] == '\0')
         ) {
        *(undefined1 *)(plVar9 + 3) = 1;
        puVar6 = *(undefined8 **)(lVar4 + 0x30);
        if (puVar6 == *(undefined8 **)(lVar4 + 0x38)) {
          FUN_140020c00(lVar4 + 0x28,puVar6,&local_90);
        }
        else {
          *puVar6 = 0;
          puVar6[1] = 0;
          if (plVar9 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar9 + 1) = (int)plVar9[1] + 1;
            UNLOCK();
          }
          *puVar6 = plVar8;
          puVar6[1] = plVar9;
          *(longlong *)(lVar4 + 0x30) = *(longlong *)(lVar4 + 0x30) + 0x10;
        }
      }
      plVar8 = local_88;
      if (local_88 != (longlong *)0x0) {
        LOCK();
        plVar12 = local_88 + 1;
        lVar4 = *plVar12;
        *(int *)plVar12 = (int)*plVar12 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*local_88)(local_88);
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
      if (plVar9 != (longlong *)0x0) {
        LOCK();
        plVar8 = plVar9 + 1;
        lVar4 = *plVar8;
        *(int *)plVar8 = (int)*plVar8 + -1;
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
      FUN_1400c7260(param_1,&local_68,6);
      plVar8 = *(longlong **)(local_68 + 0x60);
      plVar12 = plStack_60;
      for (plVar9 = *(longlong **)(local_68 + 0x58); plStack_60 = plVar12, plVar9 != plVar8;
          plVar9 = plVar9 + 2) {
        local_58 = (longlong *)0x0;
        uStack_50 = (longlong *)0x0;
        FUN_1400ad070(param_1 + 0x218,&local_58,*(undefined4 *)(*plVar9 + 0x20));
        plVar12 = local_58;
        FUN_1400eff70(local_58,plVar9);
        *(undefined4 *)(*plVar9 + 0x24) = 6;
        *(undefined4 *)(*plVar9 + 0x30) = 0;
        FUN_1400f00e0(plVar12,plVar9);
        plVar11 = uStack_50;
        lVar4 = *(longlong *)(param_1 + 400);
        if (uStack_50 != (longlong *)0x0) {
          LOCK();
          *(int *)(uStack_50 + 1) = (int)uStack_50[1] + 1;
          UNLOCK();
        }
        local_78 = (undefined4)local_58;
        uStack_74 = local_58._4_4_;
        uStack_70 = (undefined4)uStack_50;
        uStack_6c = uStack_50._4_4_;
        if (((plVar12 != (longlong *)0x0) && (0 < *(int *)(lVar4 + 0x10))) &&
           ((char)plVar12[1] == '\0')) {
          *(undefined1 *)(plVar12 + 1) = 1;
          puVar6 = *(undefined8 **)(lVar4 + 0x30);
          if (puVar6 == *(undefined8 **)(lVar4 + 0x38)) {
            FUN_140020c00(lVar4 + 0x28,puVar6,&local_78);
          }
          else {
            *puVar6 = 0;
            puVar6[1] = 0;
            if (uStack_50 != (longlong *)0x0) {
              LOCK();
              *(int *)(uStack_50 + 1) = (int)uStack_50[1] + 1;
              UNLOCK();
            }
            *puVar6 = plVar12;
            puVar6[1] = uStack_50;
            *(longlong *)(lVar4 + 0x30) = *(longlong *)(lVar4 + 0x30) + 0x10;
          }
        }
        plVar12 = (longlong *)CONCAT44(uStack_6c,uStack_70);
        if (plVar12 != (longlong *)0x0) {
          LOCK();
          plVar13 = plVar12 + 1;
          lVar4 = *plVar13;
          *(int *)plVar13 = (int)*plVar13 + -1;
          UNLOCK();
          if ((int)lVar4 == 1) {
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
        if (plVar11 != (longlong *)0x0) {
          LOCK();
          plVar12 = plVar11 + 1;
          lVar4 = *plVar12;
          *(int *)plVar12 = (int)*plVar12 + -1;
          UNLOCK();
          if ((int)lVar4 == 1) {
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
        plVar12 = plStack_60;
      }
      if (plVar12 != (longlong *)0x0) {
        LOCK();
        plVar9 = plVar12 + 1;
        lVar4 = *plVar9;
        *(int *)plVar9 = (int)*plVar9 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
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
      param_2 = local_b8;
      goto LAB_1400cd609;
    }
  }
LAB_1400ccf3a:
  plVar9 = plStack_60;
  if (plStack_60 != (longlong *)0x0) {
    LOCK();
    plVar8 = plStack_60 + 1;
    lVar4 = *plVar8;
    *(int *)plVar8 = (int)*plVar8 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plStack_60)(plStack_60);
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
LAB_1400cd609:
  local_b0 = local_b0 + 2;
  if (local_b0 == local_a8) goto LAB_1400cd61f;
  goto LAB_1400cceb0;
code_r0x0001400ccf2d:
  plVar12 = plVar12 + 2;
  if (plVar12 == *(longlong **)(lVar4 + 0x60)) goto LAB_1400ccf3a;
  goto LAB_1400ccf20;
}


=== FUN_1400cdf50 1400cdf50

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400cdf50(longlong param_1,int param_2)

{
  int *piVar1;
  longlong *plVar2;
  longlong *plVar3;
  int iVar4;
  undefined8 *puVar5;
  int iVar6;
  longlong *plVar7;
  longlong *plVar8;
  longlong lVar9;
  longlong lVar10;
  longlong lVar11;
  longlong *plVar12;
  longlong *plVar13;
  longlong lVar14;
  longlong lVar15;
  bool bVar16;
  undefined1 auStack_118 [32];
  longlong local_f8;
  longlong *local_f0;
  int local_e8;
  longlong local_e0;
  longlong *local_d8;
  longlong *local_d0;
  longlong *local_c8;
  longlong *local_c0;
  longlong *local_b8;
  longlong *local_b0;
  longlong *local_a8;
  longlong *local_a0;
  longlong *plStack_98;
  undefined8 local_90;
  longlong local_88;
  longlong *plStack_80;
  undefined8 local_78;
  longlong *plStack_70;
  longlong *local_68;
  longlong *local_60;
  longlong *plStack_58;
  longlong *local_50;
  longlong local_48;
  longlong *plStack_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_118;
  local_60 = (longlong *)0x0;
  plStack_58 = (longlong *)0x0;
  local_50 = (longlong *)0x0;
  local_78 = 0;
  plStack_70 = (longlong *)0x0;
  local_68 = (longlong *)0x0;
  plVar12 = *(longlong **)(*(longlong *)(param_1 + 0x180) + 0x330);
  plVar8 = *(longlong **)(*(longlong *)(param_1 + 0x180) + 0x328);
  plVar13 = (longlong *)0x0;
  local_f8 = param_1;
  local_e8 = param_2;
  if (plVar8 != plVar12) {
    do {
      lVar14 = *plVar8;
      if ((((*(longlong *)(lVar14 + 0x78) == 0) || (*(int *)(*(longlong *)(lVar14 + 0x78) + 8) == 0)
           ) && (*(int *)(lVar14 + 0x24) == 10)) &&
         ((*(int *)(lVar14 + 0x28) == 1 &&
          (*(longlong *)(lVar14 + 0x60) - *(longlong *)(lVar14 + 0x58) >> 4 != 0)))) {
        if (plVar13 == local_50) {
          FUN_1400207a0(&local_60,plVar13,plVar8);
          plVar13 = plStack_58;
        }
        else {
          *plVar13 = 0;
          plVar13[1] = 0;
          if (plVar8[1] != 0) {
            LOCK();
            piVar1 = (int *)(plVar8[1] + 8);
            *piVar1 = *piVar1 + 1;
            UNLOCK();
          }
          *plVar13 = *plVar8;
          plVar13[1] = plVar8[1];
          plStack_58 = plStack_58 + 2;
          plVar13 = plStack_58;
        }
      }
      plVar8 = plVar8 + 2;
    } while (plVar8 != plVar12);
  }
  plVar12 = local_60;
  local_f0 = plVar13;
  if (local_60 == plVar13) {
LAB_1400ce8e0:
    FUN_140048f50(*(undefined8 *)(param_1 + 0x180),&local_78);
    FUN_1400201d0(&local_78);
    FUN_1400201d0(&local_60);
    return 1;
  }
LAB_1400ce071:
  local_e0 = 0;
  lVar14 = *(longlong *)(*plVar12 + 0x60);
  if (*(longlong *)(lVar14 + -8) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(lVar14 + -8) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  local_48 = *(longlong *)(lVar14 + -0x10);
  local_d8 = *(longlong **)(lVar14 + -8);
  plVar8 = *(longlong **)(*plVar12 + 0x58);
  lVar14 = local_e0;
  while( true ) {
    local_e0 = lVar14;
    plStack_40 = local_d8;
    if (plVar8 == *(longlong **)(*plVar12 + 0x60)) break;
    if ((*(int *)(*plVar8 + 0x4c) == local_e8) && (*plVar8 != local_48)) {
      local_88 = 0;
      plStack_80 = (longlong *)0x0;
      FUN_14004cee0(&local_88);
      lVar11 = local_88;
      *(undefined4 *)(local_88 + 0x24) = 10;
      *(undefined4 *)(local_88 + 0x28) = 1;
      *(undefined4 *)(local_88 + 0x4c) = *(undefined4 *)(*plVar8 + 0x4c);
      *(undefined4 *)(local_88 + 0x38) = *(undefined4 *)(*plVar8 + 0x38);
      *(undefined4 *)(local_88 + 0x3c) = *(undefined4 *)(*plVar8 + 0x3c);
      *(undefined4 *)(local_88 + 0x40) = *(undefined4 *)(*plVar8 + 0x40);
      *(undefined4 *)(local_88 + 0x50) = *(undefined4 *)(*plVar8 + 0x50);
      lVar10 = *(longlong *)(param_1 + 0x180);
      piVar1 = (int *)(lVar10 + 0x418);
      *piVar1 = *piVar1 + 1;
      *(undefined4 *)(local_88 + 0x20) = *(undefined4 *)(lVar10 + 0x418);
      lVar10 = *plVar8;
      lVar15 = *(longlong *)(lVar10 + 0x78);
      if ((lVar15 == 0) || (iVar6 = *(int *)(lVar15 + 8), iVar6 == 0)) goto LAB_1400ce1bd;
      goto LAB_1400ce160;
    }
    lVar14 = lVar14 + 1;
    plVar8 = plVar8 + 2;
  }
  goto LAB_1400ce890;
  while (iVar6 != 0) {
LAB_1400ce160:
    LOCK();
    iVar4 = *(int *)(lVar15 + 8);
    bVar16 = iVar6 == iVar4;
    if (bVar16) {
      *(int *)(lVar15 + 8) = iVar6 + 1;
    }
    else {
      iVar6 = iVar4;
    }
    UNLOCK();
    if (bVar16) {
      lVar15 = *(longlong *)(lVar10 + 0x70);
      plVar7 = *(longlong **)(lVar10 + 0x78);
      if (lVar15 != 0) {
        *(undefined4 *)(local_88 + 0x44) = *(undefined4 *)(lVar15 + 0x44);
        *(undefined4 *)(local_88 + 0x34) = *(undefined4 *)(lVar15 + 0x34);
      }
      if (plVar7 != (longlong *)0x0) {
        LOCK();
        plVar2 = plVar7 + 1;
        lVar10 = *plVar2;
        *(int *)plVar2 = (int)*plVar2 + -1;
        UNLOCK();
        if ((int)lVar10 == 1) {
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
      break;
    }
  }
LAB_1400ce1bd:
  lVar10 = *(longlong *)(param_1 + 0x180);
  *(undefined8 *)(lVar11 + 0x70) = 0;
  plVar7 = *(longlong **)(lVar11 + 0x78);
  *(undefined8 *)(lVar11 + 0x78) = 0;
  if (plVar7 != (longlong *)0x0) {
    LOCK();
    piVar1 = (int *)((longlong)plVar7 + 0xc);
    iVar6 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar6 == 1) {
      (**(code **)(*plVar7 + 8))();
    }
  }
  plVar7 = *(longlong **)(lVar10 + 0x330);
  if (plVar7 == *(longlong **)(lVar10 + 0x338)) {
    FUN_1400207a0(lVar10 + 0x328,plVar7,&local_88);
  }
  else {
    *plVar7 = 0;
    plVar7[1] = 0;
    if (plStack_80 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_80 + 1) = (int)plStack_80[1] + 1;
      UNLOCK();
    }
    *plVar7 = lVar11;
    plVar7[1] = (longlong)plStack_80;
    *(longlong *)(lVar10 + 0x330) = *(longlong *)(lVar10 + 0x330) + 0x10;
  }
  plVar7 = (longlong *)FUN_1400f3188(0x40);
  if (plVar7 == (longlong *)0x0) {
    plVar7 = (longlong *)0x0;
  }
  else {
    *plVar7 = 0;
    plVar7[1] = 0;
    *(undefined4 *)(plVar7 + 1) = 1;
    *(undefined4 *)((longlong)plVar7 + 0xc) = 1;
    *plVar7 = (longlong)std::_Ref_count_obj2<UndoActionNoteInsert>::vftable;
    plVar7[2] = 0;
    plVar7[3] = 0;
    plVar7[4] = 0;
    plVar7[5] = 0;
    plVar7[6] = 0;
    plVar7[7] = 0;
    *(undefined1 *)(plVar7 + 3) = 0;
    plVar7[2] = (longlong)UndoActionNoteInsert::vftable;
    plVar7[4] = 0;
    plVar7[5] = 0;
    plVar7[6] = 0;
    plVar7[7] = 0;
  }
  plVar2 = plVar7 + 2;
  local_a0 = plVar2;
  plStack_98 = plVar7;
  FUN_1400f01f0(plVar2,&local_88);
  lVar10 = *(longlong *)(local_f8 + 400);
  if (plVar7 != (longlong *)0x0) {
    LOCK();
    *(int *)(plVar7 + 1) = (int)plVar7[1] + 1;
    UNLOCK();
  }
  local_d0 = plVar2;
  local_c8 = plVar7;
  if (((plVar2 != (longlong *)0x0) && (0 < *(int *)(lVar10 + 0x10))) && ((char)plVar7[3] == '\0')) {
    *(undefined1 *)(plVar7 + 3) = 1;
    puVar5 = *(undefined8 **)(lVar10 + 0x30);
    if (puVar5 == *(undefined8 **)(lVar10 + 0x38)) {
      FUN_140020c00(lVar10 + 0x28,puVar5,&local_d0);
    }
    else {
      *puVar5 = 0;
      puVar5[1] = 0;
      if (plVar7 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar7 + 1) = (int)plVar7[1] + 1;
        UNLOCK();
      }
      *puVar5 = plVar2;
      puVar5[1] = plVar7;
      *(longlong *)(lVar10 + 0x30) = *(longlong *)(lVar10 + 0x30) + 0x10;
    }
  }
  plVar2 = local_c8;
  if (local_c8 != (longlong *)0x0) {
    LOCK();
    plVar3 = local_c8 + 1;
    lVar10 = *plVar3;
    *(int *)plVar3 = (int)*plVar3 + -1;
    UNLOCK();
    if ((int)lVar10 == 1) {
      (**(code **)*local_c8)(local_c8);
      LOCK();
      piVar1 = (int *)((longlong)plVar2 + 0xc);
      iVar6 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar6 == 1) {
        (**(code **)(*plVar2 + 8))(plVar2);
      }
    }
  }
  if (plVar7 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar7 + 1;
    lVar10 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar10 == 1) {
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
  FUN_1400c7520(local_f8,plVar8,5);
  lVar15 = local_f8;
  lVar10 = *plVar12;
  lVar11 = (lVar14 + 1) * 0x10 + *(longlong *)(lVar10 + 0x58);
  if (lVar11 != *(longlong *)(lVar10 + 0x60)) {
    do {
      plVar8 = (longlong *)FUN_1400f3188(0x40);
      if (plVar8 == (longlong *)0x0) {
        plVar8 = (longlong *)0x0;
      }
      else {
        *plVar8 = 0;
        plVar8[1] = 0;
        *(undefined4 *)(plVar8 + 1) = 1;
        *(undefined4 *)((longlong)plVar8 + 0xc) = 1;
        *plVar8 = (longlong)std::_Ref_count_obj2<UndoActionNoteDelete>::vftable;
        plVar8[2] = 0;
        plVar8[3] = 0;
        plVar8[4] = 0;
        plVar8[5] = 0;
        plVar8[6] = 0;
        plVar8[7] = 0;
        *(undefined1 *)(plVar8 + 3) = 0;
        plVar8[4] = 0;
        plVar8[5] = 0;
        plVar8[6] = 0;
        plVar8[7] = 0;
        plVar8[2] = (longlong)UndoActionNoteDelete::vftable;
      }
      plVar13 = plVar8 + 2;
      local_a0 = plVar13;
      plStack_98 = plVar8;
      FUN_1400f01f0(plVar13,lVar11);
      lVar14 = *(longlong *)(lVar15 + 400);
      if (plVar8 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
        UNLOCK();
      }
      local_c0 = plVar13;
      local_b8 = plVar8;
      if (((plVar13 != (longlong *)0x0) && (0 < *(int *)(lVar14 + 0x10))) &&
         ((char)plVar8[3] == '\0')) {
        *(undefined1 *)(plVar8 + 3) = 1;
        puVar5 = *(undefined8 **)(lVar14 + 0x30);
        if (puVar5 == *(undefined8 **)(lVar14 + 0x38)) {
          FUN_140020c00(lVar14 + 0x28,puVar5,&local_c0);
        }
        else {
          *puVar5 = 0;
          puVar5[1] = 0;
          if (plVar8 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
            UNLOCK();
          }
          *puVar5 = plVar13;
          puVar5[1] = plVar8;
          *(longlong *)(lVar14 + 0x30) = *(longlong *)(lVar14 + 0x30) + 0x10;
        }
      }
      plVar13 = local_b8;
      if (local_b8 != (longlong *)0x0) {
        LOCK();
        plVar7 = local_b8 + 1;
        lVar14 = *plVar7;
        *(int *)plVar7 = (int)*plVar7 + -1;
        UNLOCK();
        if ((int)lVar14 == 1) {
          (**(code **)*local_b8)(local_b8);
          LOCK();
          piVar1 = (int *)((longlong)plVar13 + 0xc);
          iVar6 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plVar13 + 8))(plVar13);
          }
        }
      }
      if (plVar8 != (longlong *)0x0) {
        LOCK();
        plVar13 = plVar8 + 1;
        lVar14 = *plVar13;
        *(int *)plVar13 = (int)*plVar13 + -1;
        UNLOCK();
        if ((int)lVar14 == 1) {
          (**(code **)*plVar8)(plVar8);
          LOCK();
          piVar1 = (int *)((longlong)plVar8 + 0xc);
          iVar6 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plVar8 + 8))(plVar8);
          }
        }
      }
      lVar11 = lVar11 + 0x10;
      lVar10 = *plVar12;
    } while (lVar11 != *(longlong *)(lVar10 + 0x60));
    plVar13 = local_f0;
    lVar14 = local_e0;
  }
  plVar8 = *(longlong **)(lVar10 + 0x60);
  plVar7 = (longlong *)((lVar14 + 1) * 0x10 + *(longlong *)(lVar10 + 0x58));
  local_a0 = (longlong *)0x0;
  plStack_98 = (longlong *)0x0;
  local_90 = 0;
  if ((longlong)plVar8 - (longlong)plVar7 >> 4 != 0) {
    FUN_1400adcc0(&local_a0);
    plStack_98 = local_a0;
    for (; plVar7 != plVar8; plVar7 = plVar7 + 2) {
      *plStack_98 = 0;
      plStack_98[1] = 0;
      if (plVar7[1] != 0) {
        LOCK();
        piVar1 = (int *)(plVar7[1] + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      *plStack_98 = *plVar7;
      plStack_98[1] = plVar7[1];
      plStack_98 = plStack_98 + 2;
    }
  }
  lVar15 = local_88;
  FUN_1400477a0(local_88,&local_a0);
  FUN_1400201d0(&local_a0);
  lVar10 = local_f8;
  lVar14 = *plVar12;
  lVar11 = (local_e0 + 1) * 0x10 + *(longlong *)(lVar14 + 0x58);
  if (lVar11 != *(longlong *)(lVar14 + 0x60)) {
    do {
      plVar8 = (longlong *)FUN_1400f3188(0x40);
      if (plVar8 == (longlong *)0x0) {
        plVar8 = (longlong *)0x0;
      }
      else {
        *plVar8 = 0;
        plVar8[1] = 0;
        *(undefined4 *)(plVar8 + 1) = 1;
        *(undefined4 *)((longlong)plVar8 + 0xc) = 1;
        *plVar8 = (longlong)std::_Ref_count_obj2<UndoActionNoteInsert>::vftable;
        plVar8[2] = 0;
        plVar8[3] = 0;
        plVar8[4] = 0;
        plVar8[5] = 0;
        plVar8[6] = 0;
        plVar8[7] = 0;
        *(undefined1 *)(plVar8 + 3) = 0;
        plVar8[2] = (longlong)UndoActionNoteInsert::vftable;
        plVar8[4] = 0;
        plVar8[5] = 0;
        plVar8[6] = 0;
        plVar8[7] = 0;
      }
      plVar13 = plVar8 + 2;
      local_a0 = plVar13;
      plStack_98 = plVar8;
      FUN_1400f01f0(plVar13,lVar11);
      lVar14 = *(longlong *)(lVar10 + 400);
      if (plVar8 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
        UNLOCK();
      }
      local_b0 = plVar13;
      local_a8 = plVar8;
      if (((plVar13 != (longlong *)0x0) && (0 < *(int *)(lVar14 + 0x10))) &&
         ((char)plVar8[3] == '\0')) {
        *(undefined1 *)(plVar8 + 3) = 1;
        puVar5 = *(undefined8 **)(lVar14 + 0x30);
        if (puVar5 == *(undefined8 **)(lVar14 + 0x38)) {
          FUN_140020c00(lVar14 + 0x28,puVar5,&local_b0);
        }
        else {
          *puVar5 = 0;
          puVar5[1] = 0;
          if (plVar8 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
            UNLOCK();
          }
          *puVar5 = plVar13;
          puVar5[1] = plVar8;
          *(longlong *)(lVar14 + 0x30) = *(longlong *)(lVar14 + 0x30) + 0x10;
        }
      }
      plVar13 = local_a8;
      if (local_a8 != (longlong *)0x0) {
        LOCK();
        plVar7 = local_a8 + 1;
        lVar14 = *plVar7;
        *(int *)plVar7 = (int)*plVar7 + -1;
        UNLOCK();
        if ((int)lVar14 == 1) {
          (**(code **)*local_a8)(local_a8);
          LOCK();
          piVar1 = (int *)((longlong)plVar13 + 0xc);
          iVar6 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plVar13 + 8))(plVar13);
          }
        }
      }
      if (plVar8 != (longlong *)0x0) {
        LOCK();
        plVar13 = plVar8 + 1;
        lVar14 = *plVar13;
        *(int *)plVar13 = (int)*plVar13 + -1;
        UNLOCK();
        if ((int)lVar14 == 1) {
          (**(code **)*plVar8)(plVar8);
          LOCK();
          piVar1 = (int *)((longlong)plVar8 + 0xc);
          iVar6 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plVar8 + 8))(plVar8);
          }
        }
      }
      lVar11 = lVar11 + 0x10;
      lVar14 = *plVar12;
    } while (lVar11 != *(longlong *)(lVar14 + 0x60));
    plVar13 = local_f0;
    lVar15 = local_88;
  }
  lVar10 = *(longlong *)(lVar14 + 0x60);
  if ((local_e0 + 1) * 0x10 + *(longlong *)(lVar14 + 0x58) != lVar10) {
    lVar9 = FUN_14004d050(lVar10,lVar10);
    lVar10 = *(longlong *)(lVar14 + 0x60);
    for (lVar11 = lVar9; lVar11 != lVar10; lVar11 = lVar11 + 0x10) {
      FUN_1400206a0(lVar11);
    }
    *(longlong *)(lVar14 + 0x60) = lVar9;
  }
  if (plStack_70 == local_68) {
    FUN_1400207a0(&local_78,plStack_70,plVar12);
  }
  else {
    *plStack_70 = 0;
    plStack_70[1] = 0;
    if (plVar12[1] != 0) {
      LOCK();
      piVar1 = (int *)(plVar12[1] + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    *plStack_70 = *plVar12;
    plStack_70[1] = plVar12[1];
    plStack_70 = plStack_70 + 2;
  }
  if (plStack_70 == local_68) {
    FUN_1400207a0(&local_78,plStack_70,&local_88);
  }
  else {
    *plStack_70 = 0;
    plStack_70[1] = 0;
    if (plStack_80 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_80 + 1) = (int)plStack_80[1] + 1;
      UNLOCK();
    }
    *plStack_70 = lVar15;
    plStack_70[1] = (longlong)plStack_80;
    plStack_70 = plStack_70 + 2;
  }
  plVar8 = plStack_80;
  if (plStack_80 != (longlong *)0x0) {
    LOCK();
    plVar7 = plStack_80 + 1;
    lVar14 = *plVar7;
    *(int *)plVar7 = (int)*plVar7 + -1;
    UNLOCK();
    if ((int)lVar14 == 1) {
      (**(code **)*plStack_80)(plStack_80);
      LOCK();
      piVar1 = (int *)((longlong)plVar8 + 0xc);
      iVar6 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar6 == 1) {
        (**(code **)(*plVar8 + 8))(plVar8);
      }
    }
  }
  param_1 = local_f8;
LAB_1400ce890:
  plVar8 = local_d8;
  if (local_d8 != (longlong *)0x0) {
    LOCK();
    plVar7 = local_d8 + 1;
    lVar14 = *plVar7;
    *(int *)plVar7 = (int)*plVar7 + -1;
    UNLOCK();
    if ((int)lVar14 == 1) {
      (**(code **)*local_d8)(local_d8);
      LOCK();
      piVar1 = (int *)((longlong)plVar8 + 0xc);
      iVar6 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar6 == 1) {
        (**(code **)(*plVar8 + 8))(plVar8);
      }
    }
  }
  plVar12 = plVar12 + 2;
  if (plVar12 == plVar13) goto LAB_1400ce8e0;
  goto LAB_1400ce071;
}


=== FUN_1400c5f30 1400c5f30

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400c5f30(longlong param_1,longlong *param_2)

{
  int *piVar1;
  int iVar2;
  longlong lVar3;
  undefined8 *puVar4;
  undefined8 uVar5;
  double dVar6;
  double dVar7;
  int iVar8;
  ulonglong uVar9;
  undefined8 *puVar10;
  longlong lVar11;
  longlong *plVar12;
  longlong *plVar13;
  longlong *plVar14;
  longlong *plVar15;
  longlong *plVar16;
  longlong *plVar17;
  bool bVar18;
  float fVar19;
  undefined1 auStack_1a8 [32];
  undefined4 local_188;
  char local_178;
  longlong local_170;
  longlong local_168;
  longlong local_160;
  undefined8 *local_158;
  longlong *local_150;
  longlong *local_148;
  longlong *local_140;
  longlong *local_138;
  longlong *local_130;
  longlong *local_128;
  longlong *local_120;
  longlong *local_118;
  longlong *local_110;
  longlong *local_108;
  longlong *local_f8;
  longlong *plStack_f0;
  longlong local_e8;
  longlong *plStack_e0;
  undefined8 *local_d8;
  longlong *plStack_d0;
  longlong *local_c8;
  longlong *plStack_c0;
  longlong *local_b8;
  longlong *plStack_b0;
  longlong *local_a8;
  longlong *local_98;
  longlong *plStack_90;
  longlong local_88;
  longlong *plStack_80;
  ulonglong local_78;
  
  dVar7 = DAT_140398678;
  local_78 = DAT_1403f19c0 ^ (ulonglong)auStack_1a8;
  local_d8 = (undefined8 *)*param_2;
  local_158 = (undefined8 *)param_2[1];
  local_170 = param_1;
  if (local_d8 != local_158) {
    do {
      puVar10 = local_d8;
      local_88 = 0;
      plStack_80 = (longlong *)0x0;
      local_188 = 0;
      local_88 = FUN_1402cebe8(*local_d8,0,&ChuniChartObject::RTTI_Type_Descriptor,
                               &ChuniNote::RTTI_Type_Descriptor);
      if (local_88 == 0) {
        local_88 = 0;
        plStack_80 = (longlong *)0x0;
      }
      else {
        if (puVar10[1] != 0) {
          LOCK();
          piVar1 = (int *)(puVar10[1] + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        plStack_80 = (longlong *)puVar10[1];
      }
      plVar16 = plStack_80;
      if (local_88 == 0) {
        local_e8 = 0;
        plStack_e0 = (longlong *)0x0;
        local_188 = 0;
        local_e8 = FUN_1402cebe8(*puVar10,0,&ChuniChartObject::RTTI_Type_Descriptor,
                                 &ChuniChartEventBPMChange::RTTI_Type_Descriptor);
        if (local_e8 == 0) {
          local_e8 = 0;
          plStack_e0 = (longlong *)0x0;
        }
        else {
          if (puVar10[1] != 0) {
            LOCK();
            piVar1 = (int *)(puVar10[1] + 8);
            *piVar1 = *piVar1 + 1;
            UNLOCK();
          }
          plStack_e0 = (longlong *)puVar10[1];
        }
        if (local_e8 == 0) {
          local_f8 = (longlong *)0x0;
          plStack_f0 = (longlong *)0x0;
          local_188 = 0;
          local_f8 = (longlong *)
                     FUN_1402cebe8(*puVar10,0,&ChuniChartObject::RTTI_Type_Descriptor,
                                   &ChuniChartEventTimeline::RTTI_Type_Descriptor);
          if (local_f8 == (longlong *)0x0) {
            local_f8 = (longlong *)0x0;
            plStack_f0 = (longlong *)0x0;
          }
          else {
            if (puVar10[1] != 0) {
              LOCK();
              piVar1 = (int *)(puVar10[1] + 8);
              *piVar1 = *piVar1 + 1;
              UNLOCK();
            }
            plStack_f0 = (longlong *)puVar10[1];
          }
          if (local_f8 == (longlong *)0x0) {
            local_c8 = (longlong *)0x0;
            plStack_c0 = (longlong *)0x0;
            local_188 = 0;
            local_c8 = (longlong *)
                       FUN_1402cebe8(*puVar10,0,&ChuniChartObject::RTTI_Type_Descriptor,
                                     &ChuniChartEventNoteSpeedModifier::RTTI_Type_Descriptor);
            if (local_c8 == (longlong *)0x0) {
              local_c8 = (longlong *)0x0;
              plStack_c0 = (longlong *)0x0;
            }
            else {
              if (puVar10[1] != 0) {
                LOCK();
                piVar1 = (int *)(puVar10[1] + 8);
                *piVar1 = *piVar1 + 1;
                UNLOCK();
              }
              plStack_c0 = (longlong *)puVar10[1];
            }
            if (local_c8 == (longlong *)0x0) {
              local_d8 = (undefined8 *)0x0;
              plStack_d0 = (longlong *)0x0;
              local_188 = 0;
              local_d8 = (undefined8 *)
                         FUN_1402cebe8(*puVar10,0,&ChuniChartObject::RTTI_Type_Descriptor,
                                       &ChuniChartEventBeatChange::RTTI_Type_Descriptor);
              if (local_d8 == (undefined8 *)0x0) {
                local_d8 = (undefined8 *)0x0;
                plStack_d0 = (longlong *)0x0;
              }
              else {
                if (puVar10[1] != 0) {
                  LOCK();
                  piVar1 = (int *)(puVar10[1] + 8);
                  *piVar1 = *piVar1 + 1;
                  UNLOCK();
                }
                plStack_d0 = (longlong *)puVar10[1];
              }
              plVar14 = plStack_d0;
              if (local_d8 != (undefined8 *)0x0) {
                plVar14 = (longlong *)FUN_1400f3188(0x30);
                if (plVar14 == (longlong *)0x0) {
                  plVar14 = (longlong *)0x0;
                }
                else {
                  *plVar14 = 0;
                  plVar14[1] = 0;
                  *(undefined4 *)(plVar14 + 1) = 1;
                  *(undefined4 *)((longlong)plVar14 + 0xc) = 1;
                  *plVar14 = (longlong)
                             std::_Ref_count_obj2<UndoActionEventDelete<ChuniChartEventBeatChange>_>
                             ::vftable;
                  plVar14[2] = 0;
                  plVar14[3] = 0;
                  plVar14[4] = 0;
                  plVar14[5] = 0;
                  *(undefined1 *)(plVar14 + 3) = 0;
                  plVar14[4] = 0;
                  plVar14[5] = 0;
                  plVar14[2] = (longlong)UndoActionEventDelete<ChuniChartEventBeatChange>::vftable;
                }
                plVar13 = plVar14 + 2;
                if (plStack_d0 != (longlong *)0x0) {
                  LOCK();
                  *(int *)(plStack_d0 + 1) = (int)plStack_d0[1] + 1;
                  UNLOCK();
                }
                plVar14[4] = (longlong)local_d8;
                plVar12 = (longlong *)plVar14[5];
                plVar14[5] = (longlong)plStack_d0;
                local_98 = plVar13;
                plStack_90 = plVar14;
                if (plVar12 != (longlong *)0x0) {
                  LOCK();
                  plVar15 = plVar12 + 1;
                  lVar11 = *plVar15;
                  *(int *)plVar15 = (int)*plVar15 + -1;
                  UNLOCK();
                  if ((int)lVar11 == 1) {
                    (**(code **)*plVar12)(plVar12);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar12 + 0xc);
                    iVar8 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    if (iVar8 == 1) {
                      (**(code **)(*plVar12 + 8))(plVar12);
                    }
                  }
                }
                lVar11 = *(longlong *)(param_1 + 400);
                if (plVar14 != (longlong *)0x0) {
                  LOCK();
                  *(int *)(plVar14 + 1) = (int)plVar14[1] + 1;
                  UNLOCK();
                }
                local_110 = plVar13;
                local_108 = plVar14;
                if (((plVar13 != (longlong *)0x0) && (0 < *(int *)(lVar11 + 0x10))) &&
                   ((char)plVar14[3] == '\0')) {
                  *(undefined1 *)(plVar14 + 3) = 1;
                  puVar4 = *(undefined8 **)(lVar11 + 0x30);
                  if (puVar4 == *(undefined8 **)(lVar11 + 0x38)) {
                    FUN_140020c00(lVar11 + 0x28,puVar4,&local_110);
                  }
                  else {
                    *puVar4 = 0;
                    puVar4[1] = 0;
                    if (plVar14 != (longlong *)0x0) {
                      LOCK();
                      *(int *)(plVar14 + 1) = (int)plVar14[1] + 1;
                      UNLOCK();
                    }
                    *puVar4 = plVar13;
                    puVar4[1] = plVar14;
                    *(longlong *)(lVar11 + 0x30) = *(longlong *)(lVar11 + 0x30) + 0x10;
                  }
                }
                plVar13 = local_108;
                if (local_108 != (longlong *)0x0) {
                  LOCK();
                  plVar12 = local_108 + 1;
                  lVar11 = *plVar12;
                  *(int *)plVar12 = (int)*plVar12 + -1;
                  UNLOCK();
                  if ((int)lVar11 == 1) {
                    (**(code **)*local_108)(local_108);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar13 + 0xc);
                    iVar8 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    if (iVar8 == 1) {
                      (**(code **)(*plVar13 + 8))(plVar13);
                    }
                  }
                }
                lVar11 = *(longlong *)(param_1 + 0x180);
                if (*(longlong **)(lVar11 + 0x370) != *(longlong **)(lVar11 + 0x378)) {
                  plVar13 = *(longlong **)(lVar11 + 0x370);
                  do {
                    plVar12 = plVar13 + 2;
                    if (*(int *)(local_d8 + 1) == *(int *)(*plVar13 + 8)) {
                      FUN_14004d050();
                      FUN_1400206a0(*(longlong *)(lVar11 + 0x378) + -0x10);
                      *(longlong *)(lVar11 + 0x378) = *(longlong *)(lVar11 + 0x378) + -0x10;
                      break;
                    }
                    plVar13 = plVar12;
                  } while (plVar12 != *(longlong **)(lVar11 + 0x378));
                }
                if (plVar14 != (longlong *)0x0) {
                  LOCK();
                  plVar13 = plVar14 + 1;
                  lVar11 = *plVar13;
                  *(int *)plVar13 = (int)*plVar13 + -1;
                  UNLOCK();
                  if ((int)lVar11 == 1) {
                    (**(code **)*plVar14)(plVar14);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar14 + 0xc);
                    iVar8 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    if (iVar8 == 1) {
                      (**(code **)(*plVar14 + 8))(plVar14);
                    }
                  }
                }
                plVar14 = plStack_d0;
              }
            }
            else {
              plVar14 = (longlong *)FUN_1400f3188(0x30);
              if (plVar14 == (longlong *)0x0) {
                plVar14 = (longlong *)0x0;
              }
              else {
                *plVar14 = 0;
                plVar14[1] = 0;
                *(undefined4 *)(plVar14 + 1) = 1;
                *(undefined4 *)((longlong)plVar14 + 0xc) = 1;
                *plVar14 = (longlong)
                           std::
                           _Ref_count_obj2<UndoActionEventDelete<ChuniChartEventNoteSpeedModifier>_>
                           ::vftable;
                plVar14[2] = 0;
                plVar14[3] = 0;
                plVar14[4] = 0;
                plVar14[5] = 0;
                *(undefined1 *)(plVar14 + 3) = 0;
                plVar14[4] = 0;
                plVar14[5] = 0;
                plVar14[2] = (longlong)
                             UndoActionEventDelete<ChuniChartEventNoteSpeedModifier>::vftable;
              }
              plVar13 = plVar14 + 2;
              if (plStack_c0 != (longlong *)0x0) {
                LOCK();
                *(int *)(plStack_c0 + 1) = (int)plStack_c0[1] + 1;
                UNLOCK();
              }
              plVar14[4] = (longlong)local_c8;
              plVar12 = (longlong *)plVar14[5];
              plVar14[5] = (longlong)plStack_c0;
              local_98 = plVar13;
              plStack_90 = plVar14;
              if (plVar12 != (longlong *)0x0) {
                LOCK();
                plVar15 = plVar12 + 1;
                lVar11 = *plVar15;
                *(int *)plVar15 = (int)*plVar15 + -1;
                UNLOCK();
                if ((int)lVar11 == 1) {
                  (**(code **)*plVar12)(plVar12);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar12 + 0xc);
                  iVar8 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar8 == 1) {
                    (**(code **)(*plVar12 + 8))(plVar12);
                  }
                }
              }
              lVar11 = *(longlong *)(param_1 + 400);
              if (plVar14 != (longlong *)0x0) {
                LOCK();
                *(int *)(plVar14 + 1) = (int)plVar14[1] + 1;
                UNLOCK();
              }
              local_120 = plVar13;
              local_118 = plVar14;
              if (((plVar13 != (longlong *)0x0) && (0 < *(int *)(lVar11 + 0x10))) &&
                 ((char)plVar14[3] == '\0')) {
                *(undefined1 *)(plVar14 + 3) = 1;
                puVar4 = *(undefined8 **)(lVar11 + 0x30);
                if (puVar4 == *(undefined8 **)(lVar11 + 0x38)) {
                  FUN_140020c00(lVar11 + 0x28,puVar4,&local_120);
                }
                else {
                  *puVar4 = 0;
                  puVar4[1] = 0;
                  if (plVar14 != (longlong *)0x0) {
                    LOCK();
                    *(int *)(plVar14 + 1) = (int)plVar14[1] + 1;
                    UNLOCK();
                  }
                  *puVar4 = plVar13;
                  puVar4[1] = plVar14;
                  *(longlong *)(lVar11 + 0x30) = *(longlong *)(lVar11 + 0x30) + 0x10;
                }
              }
              plVar13 = local_118;
              if (local_118 != (longlong *)0x0) {
                LOCK();
                plVar12 = local_118 + 1;
                lVar11 = *plVar12;
                *(int *)plVar12 = (int)*plVar12 + -1;
                UNLOCK();
                if ((int)lVar11 == 1) {
                  (**(code **)*local_118)(local_118);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar13 + 0xc);
                  iVar8 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar8 == 1) {
                    (**(code **)(*plVar13 + 8))(plVar13);
                  }
                }
              }
              lVar11 = *(longlong *)(param_1 + 0x180);
              if (*(longlong **)(lVar11 + 0x388) != *(longlong **)(lVar11 + 0x390)) {
                plVar13 = *(longlong **)(lVar11 + 0x388);
                do {
                  plVar12 = plVar13 + 2;
                  if ((int)local_c8[1] == *(int *)(*plVar13 + 8)) {
                    FUN_14004d050();
                    FUN_1400206a0(*(longlong *)(lVar11 + 0x390) + -0x10);
                    *(longlong *)(lVar11 + 0x390) = *(longlong *)(lVar11 + 0x390) + -0x10;
                    break;
                  }
                  plVar13 = plVar12;
                } while (plVar12 != *(longlong **)(lVar11 + 0x390));
              }
            }
            if (plVar14 != (longlong *)0x0) {
              LOCK();
              plVar13 = plVar14 + 1;
              lVar11 = *plVar13;
              *(int *)plVar13 = (int)*plVar13 + -1;
              UNLOCK();
              if ((int)lVar11 == 1) {
                (**(code **)*plVar14)(plVar14);
                LOCK();
                piVar1 = (int *)((longlong)plVar14 + 0xc);
                iVar8 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar8 == 1) {
                  (**(code **)(*plVar14 + 8))(plVar14);
                }
              }
            }
            plVar14 = plStack_c0;
          }
          else {
            local_98 = (longlong *)FUN_1400f3188(0x30);
            if (local_98 == (longlong *)0x0) {
              plVar14 = (longlong *)0x0;
            }
            else {
              *local_98 = 0;
              local_98[1] = 0;
              *(undefined4 *)(local_98 + 1) = 1;
              *(undefined4 *)((longlong)local_98 + 0xc) = 1;
              *local_98 = (longlong)
                          std::_Ref_count_obj2<UndoActionEventDelete<ChuniChartEventTimeline>_>::
                          vftable;
              local_98[2] = 0;
              local_98[3] = 0;
              local_98[4] = 0;
              local_98[5] = 0;
              *(undefined1 *)(local_98 + 3) = 0;
              local_98[4] = 0;
              local_98[5] = 0;
              local_98[2] = (longlong)UndoActionEventDelete<ChuniChartEventTimeline>::vftable;
              plVar14 = local_98;
            }
            plVar13 = plVar14 + 2;
            if (plStack_f0 != (longlong *)0x0) {
              LOCK();
              *(int *)(plStack_f0 + 1) = (int)plStack_f0[1] + 1;
              UNLOCK();
            }
            plVar14[4] = (longlong)local_f8;
            plVar12 = (longlong *)plVar14[5];
            plVar14[5] = (longlong)plStack_f0;
            local_c8 = plVar13;
            plStack_c0 = plVar14;
            if (plVar12 != (longlong *)0x0) {
              LOCK();
              plVar15 = plVar12 + 1;
              lVar11 = *plVar15;
              *(int *)plVar15 = (int)*plVar15 + -1;
              UNLOCK();
              if ((int)lVar11 == 1) {
                (**(code **)*plVar12)(plVar12);
                LOCK();
                piVar1 = (int *)((longlong)plVar12 + 0xc);
                iVar8 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar8 == 1) {
                  (**(code **)(*plVar12 + 8))(plVar12);
                }
              }
            }
            lVar11 = *(longlong *)(param_1 + 400);
            if (plVar14 != (longlong *)0x0) {
              LOCK();
              *(int *)(plVar14 + 1) = (int)plVar14[1] + 1;
              UNLOCK();
            }
            local_130 = plVar13;
            local_128 = plVar14;
            if (((plVar13 != (longlong *)0x0) && (0 < *(int *)(lVar11 + 0x10))) &&
               ((char)plVar14[3] == '\0')) {
              *(undefined1 *)(plVar14 + 3) = 1;
              puVar4 = *(undefined8 **)(lVar11 + 0x30);
              if (puVar4 == *(undefined8 **)(lVar11 + 0x38)) {
                FUN_140020c00(lVar11 + 0x28,puVar4,&local_130);
              }
              else {
                *puVar4 = 0;
                puVar4[1] = 0;
                if (plVar14 != (longlong *)0x0) {
                  LOCK();
                  *(int *)(plVar14 + 1) = (int)plVar14[1] + 1;
                  UNLOCK();
                }
                *puVar4 = plVar13;
                puVar4[1] = plVar14;
                *(longlong *)(lVar11 + 0x30) = *(longlong *)(lVar11 + 0x30) + 0x10;
              }
            }
            plVar13 = local_128;
            if (local_128 != (longlong *)0x0) {
              LOCK();
              plVar12 = local_128 + 1;
              lVar11 = *plVar12;
              *(int *)plVar12 = (int)*plVar12 + -1;
              UNLOCK();
              if ((int)lVar11 == 1) {
                (**(code **)*local_128)(local_128);
                LOCK();
                piVar1 = (int *)((longlong)plVar13 + 0xc);
                iVar8 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar8 == 1) {
                  (**(code **)(*plVar13 + 8))(plVar13);
                }
              }
            }
            lVar11 = *(longlong *)(param_1 + 0x180);
            if (*(longlong **)(lVar11 + 0x340) != *(longlong **)(lVar11 + 0x348)) {
              plVar13 = *(longlong **)(lVar11 + 0x340);
              do {
                plVar12 = plVar13 + 2;
                if ((int)local_f8[1] == *(int *)(*plVar13 + 8)) {
                  FUN_14004d050();
                  FUN_1400206a0(*(longlong *)(lVar11 + 0x348) + -0x10);
                  *(longlong *)(lVar11 + 0x348) = *(longlong *)(lVar11 + 0x348) + -0x10;
                  break;
                }
                plVar13 = plVar12;
              } while (plVar12 != *(longlong **)(lVar11 + 0x348));
            }
          }
          if (plVar14 != (longlong *)0x0) {
            LOCK();
            plVar13 = plVar14 + 1;
            lVar11 = *plVar13;
            *(int *)plVar13 = (int)*plVar13 + -1;
            UNLOCK();
            if ((int)lVar11 == 1) {
              (**(code **)*plVar14)(plVar14);
              LOCK();
              piVar1 = (int *)((longlong)plVar14 + 0xc);
              iVar8 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar8 == 1) {
                (**(code **)(*plVar14 + 8))(plVar14);
              }
            }
          }
          plVar14 = plStack_f0;
        }
        else {
          local_98 = (longlong *)FUN_1400f3188(0x30);
          if (local_98 == (longlong *)0x0) {
            plVar14 = (longlong *)0x0;
          }
          else {
            *local_98 = 0;
            local_98[1] = 0;
            *(undefined4 *)(local_98 + 1) = 1;
            *(undefined4 *)((longlong)local_98 + 0xc) = 1;
            *local_98 = (longlong)
                        std::_Ref_count_obj2<UndoActionEventDelete<ChuniChartEventBPMChange>_>::
                        vftable;
            local_98[2] = 0;
            local_98[3] = 0;
            local_98[4] = 0;
            local_98[5] = 0;
            *(undefined1 *)(local_98 + 3) = 0;
            local_98[4] = 0;
            local_98[5] = 0;
            local_98[2] = (longlong)UndoActionEventDelete<ChuniChartEventBPMChange>::vftable;
            plVar14 = local_98;
          }
          plVar13 = plVar14 + 2;
          if (plStack_e0 != (longlong *)0x0) {
            LOCK();
            *(int *)(plStack_e0 + 1) = (int)plStack_e0[1] + 1;
            UNLOCK();
          }
          plVar14[4] = local_e8;
          plVar12 = (longlong *)plVar14[5];
          plVar14[5] = (longlong)plStack_e0;
          local_f8 = plVar13;
          plStack_f0 = plVar14;
          if (plVar12 != (longlong *)0x0) {
            LOCK();
            plVar15 = plVar12 + 1;
            lVar11 = *plVar15;
            *(int *)plVar15 = (int)*plVar15 + -1;
            UNLOCK();
            if ((int)lVar11 == 1) {
              (**(code **)*plVar12)(plVar12);
              LOCK();
              piVar1 = (int *)((longlong)plVar12 + 0xc);
              iVar8 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar8 == 1) {
                (**(code **)(*plVar12 + 8))(plVar12);
              }
            }
          }
          lVar11 = *(longlong *)(param_1 + 400);
          if (plVar14 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar14 + 1) = (int)plVar14[1] + 1;
            UNLOCK();
          }
          local_140 = plVar13;
          local_138 = plVar14;
          if (((plVar13 != (longlong *)0x0) && (0 < *(int *)(lVar11 + 0x10))) &&
             ((char)plVar14[3] == '\0')) {
            *(undefined1 *)(plVar14 + 3) = 1;
            puVar4 = *(undefined8 **)(lVar11 + 0x30);
            if (puVar4 == *(undefined8 **)(lVar11 + 0x38)) {
              FUN_140020c00(lVar11 + 0x28,puVar4,&local_140);
            }
            else {
              *puVar4 = 0;
              puVar4[1] = 0;
              if (plVar14 != (longlong *)0x0) {
                LOCK();
                *(int *)(plVar14 + 1) = (int)plVar14[1] + 1;
                UNLOCK();
              }
              *puVar4 = plVar13;
              puVar4[1] = plVar14;
              *(longlong *)(lVar11 + 0x30) = *(longlong *)(lVar11 + 0x30) + 0x10;
            }
          }
          plVar13 = local_138;
          if (local_138 != (longlong *)0x0) {
            LOCK();
            plVar12 = local_138 + 1;
            lVar11 = *plVar12;
            *(int *)plVar12 = (int)*plVar12 + -1;
            UNLOCK();
            if ((int)lVar11 == 1) {
              (**(code **)*local_138)(local_138);
              LOCK();
              piVar1 = (int *)((longlong)plVar13 + 0xc);
              iVar8 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar8 == 1) {
                (**(code **)(*plVar13 + 8))(plVar13);
              }
            }
          }
          lVar11 = *(longlong *)(param_1 + 0x180);
          if (*(longlong **)(lVar11 + 0x358) != *(longlong **)(lVar11 + 0x360)) {
            plVar13 = *(longlong **)(lVar11 + 0x358);
            do {
              plVar12 = plVar13 + 2;
              if (*(int *)(local_e8 + 8) == *(int *)(*plVar13 + 8)) {
                FUN_14004d050();
                FUN_1400206a0(*(longlong *)(lVar11 + 0x360) + -0x10);
                *(longlong *)(lVar11 + 0x360) = *(longlong *)(lVar11 + 0x360) + -0x10;
                break;
              }
              plVar13 = plVar12;
            } while (plVar12 != *(longlong **)(lVar11 + 0x360));
          }
        }
        if (plVar14 != (longlong *)0x0) {
          LOCK();
          plVar13 = plVar14 + 1;
          lVar11 = *plVar13;
          *(int *)plVar13 = (int)*plVar13 + -1;
          UNLOCK();
          if ((int)lVar11 == 1) {
            (**(code **)*plVar14)(plVar14);
            LOCK();
            piVar1 = (int *)((longlong)plVar14 + 0xc);
            iVar8 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar8 == 1) {
              (**(code **)(*plVar14 + 8))(plVar14);
            }
          }
        }
        plVar14 = plStack_e0;
        if (plStack_e0 != (longlong *)0x0) {
          LOCK();
          plVar13 = plStack_e0 + 1;
          lVar11 = *plVar13;
          *(int *)plVar13 = (int)*plVar13 + -1;
          UNLOCK();
          if ((int)lVar11 == 1) {
            (**(code **)*plStack_e0)(plStack_e0);
            LOCK();
            piVar1 = (int *)((longlong)plVar14 + 0xc);
            iVar8 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar8 == 1) {
              lVar11 = *plVar14;
LAB_1400c71c8:
              (**(code **)(lVar11 + 8))(plVar14);
            }
          }
        }
LAB_1400c71cc:
        if (plVar16 != (longlong *)0x0) {
          LOCK();
          plVar14 = plVar16 + 1;
          lVar11 = *plVar14;
          *(int *)plVar14 = (int)*plVar14 + -1;
          UNLOCK();
          if ((int)lVar11 == 1) {
            (**(code **)*plVar16)(plVar16);
            LOCK();
            piVar1 = (int *)((longlong)plVar16 + 0xc);
            iVar8 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar8 == 1) {
              (**(code **)(*plVar16 + 8))(plVar16);
            }
          }
        }
      }
      else {
        local_e8 = 0;
        plStack_e0 = (longlong *)0x0;
        lVar11 = *(longlong *)(local_88 + 0x78);
        if (lVar11 != 0) {
          iVar8 = *(int *)(lVar11 + 8);
          do {
            if (iVar8 == 0) goto LAB_1400c604a;
            LOCK();
            iVar2 = *(int *)(lVar11 + 8);
            bVar18 = iVar8 == iVar2;
            if (bVar18) {
              *(int *)(lVar11 + 8) = iVar8 + 1;
            }
            else {
              iVar8 = iVar2;
            }
            UNLOCK();
          } while (!bVar18);
          local_e8 = *(longlong *)(local_88 + 0x70);
          plStack_e0 = *(longlong **)(local_88 + 0x78);
        }
LAB_1400c604a:
        plVar14 = plStack_e0;
        lVar11 = local_e8;
        if (1 < *(int *)(local_88 + 0x28) - 5U) {
LAB_1400c643f:
          local_98 = (longlong *)FUN_1400f3188(0x40);
          if (local_98 == (longlong *)0x0) {
            plVar13 = (longlong *)0x0;
          }
          else {
            *local_98 = 0;
            local_98[1] = 0;
            *(undefined4 *)(local_98 + 1) = 1;
            *(undefined4 *)((longlong)local_98 + 0xc) = 1;
            *local_98 = (longlong)std::_Ref_count_obj2<UndoActionNoteDelete>::vftable;
            local_98[2] = 0;
            local_98[3] = 0;
            local_98[4] = 0;
            local_98[5] = 0;
            local_98[6] = 0;
            local_98[7] = 0;
            *(undefined1 *)(local_98 + 3) = 0;
            local_98[4] = 0;
            local_98[5] = 0;
            local_98[6] = 0;
            local_98[7] = 0;
            local_98[2] = (longlong)UndoActionNoteDelete::vftable;
            plVar13 = local_98;
          }
          plVar16 = plVar13 + 2;
          local_f8 = plVar16;
          plStack_f0 = plVar13;
          FUN_1400f01f0(plVar16,&local_88);
          lVar3 = *(longlong *)(param_1 + 400);
          if (plVar13 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar13 + 1) = (int)plVar13[1] + 1;
            UNLOCK();
          }
          local_150 = plVar16;
          local_148 = plVar13;
          if (((plVar16 != (longlong *)0x0) && (0 < *(int *)(lVar3 + 0x10))) &&
             ((char)plVar13[3] == '\0')) {
            *(undefined1 *)(plVar13 + 3) = 1;
            puVar4 = *(undefined8 **)(lVar3 + 0x30);
            if (puVar4 == *(undefined8 **)(lVar3 + 0x38)) {
              FUN_140020c00(lVar3 + 0x28,puVar4,&local_150);
            }
            else {
              *puVar4 = 0;
              puVar4[1] = 0;
              if (plVar13 != (longlong *)0x0) {
                LOCK();
                *(int *)(plVar13 + 1) = (int)plVar13[1] + 1;
                UNLOCK();
              }
              *puVar4 = plVar16;
              puVar4[1] = plVar13;
              *(longlong *)(lVar3 + 0x30) = *(longlong *)(lVar3 + 0x30) + 0x10;
            }
          }
          plVar16 = local_148;
          if (local_148 != (longlong *)0x0) {
            LOCK();
            plVar12 = local_148 + 1;
            lVar3 = *plVar12;
            *(int *)plVar12 = (int)*plVar12 + -1;
            UNLOCK();
            if ((int)lVar3 == 1) {
              (**(code **)*local_148)(local_148);
              LOCK();
              piVar1 = (int *)((longlong)plVar16 + 0xc);
              iVar8 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar8 == 1) {
                (**(code **)(*plVar16 + 8))(plVar16);
              }
            }
          }
          plVar16 = plStack_80;
          if (lVar11 == 0) {
            lVar11 = *(longlong *)(param_1 + 0x180);
            if (plStack_80 != (longlong *)0x0) {
              LOCK();
              *(int *)(plStack_80 + 1) = (int)plStack_80[1] + 1;
              UNLOCK();
            }
            for (plVar12 = *(longlong **)(lVar11 + 0x328);
                (plVar12 != *(longlong **)(lVar11 + 0x330) && (*plVar12 != local_88));
                plVar12 = plVar12 + 2) {
            }
            if (plStack_80 != (longlong *)0x0) {
              LOCK();
              plVar15 = plStack_80 + 1;
              lVar3 = *plVar15;
              *(int *)plVar15 = (int)*plVar15 + -1;
              UNLOCK();
              if ((int)lVar3 == 1) {
                (**(code **)*plStack_80)(plStack_80);
                LOCK();
                piVar1 = (int *)((longlong)plVar16 + 0xc);
                iVar8 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar8 == 1) {
                  (**(code **)(*plVar16 + 8))(plVar16);
                }
              }
            }
            if (plVar12 != *(longlong **)(lVar11 + 0x330)) {
              FUN_14004d050(plVar12 + 2,*(longlong **)(lVar11 + 0x330),plVar12);
              FUN_1400206a0(*(longlong *)(lVar11 + 0x330) + -0x10);
              *(longlong *)(lVar11 + 0x330) = *(longlong *)(lVar11 + 0x330) + -0x10;
            }
          }
          else {
            if (plStack_80 != (longlong *)0x0) {
              LOCK();
              *(int *)(plStack_80 + 1) = (int)plStack_80[1] + 1;
              UNLOCK();
            }
            for (plVar12 = *(longlong **)(lVar11 + 0x58);
                (plVar12 != *(longlong **)(lVar11 + 0x60) && (*plVar12 != local_88));
                plVar12 = plVar12 + 2) {
            }
            if (plStack_80 != (longlong *)0x0) {
              LOCK();
              plVar15 = plStack_80 + 1;
              lVar3 = *plVar15;
              *(int *)plVar15 = (int)*plVar15 + -1;
              UNLOCK();
              if ((int)lVar3 == 1) {
                (**(code **)*plStack_80)(plStack_80);
                LOCK();
                piVar1 = (int *)((longlong)plVar16 + 0xc);
                iVar8 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar8 == 1) {
                  (**(code **)(*plVar16 + 8))(plVar16);
                }
              }
            }
            if (plVar12 != *(longlong **)(lVar11 + 0x60)) {
              FUN_14004d050(plVar12 + 2,*(longlong **)(lVar11 + 0x60),plVar12);
              FUN_1400206a0(*(longlong *)(lVar11 + 0x60) + -0x10);
              *(longlong *)(lVar11 + 0x60) = *(longlong *)(lVar11 + 0x60) + -0x10;
            }
            uVar5 = *(undefined8 *)(param_1 + 0x180);
            FUN_140047d60(lVar11,&local_168);
            local_b8 = (longlong *)0x0;
            plStack_b0 = (longlong *)0x0;
            local_a8 = (longlong *)0x0;
            FUN_1400adcc0(&local_b8,1);
            *local_b8 = 0;
            local_b8[1] = 0;
            if (local_160 != 0) {
              LOCK();
              *(int *)(local_160 + 8) = *(int *)(local_160 + 8) + 1;
              UNLOCK();
            }
            *local_b8 = local_168;
            local_b8[1] = local_160;
            plStack_b0 = local_b8 + 2;
            FUN_140048f50(uVar5,&local_b8);
            FUN_1400201d0(&local_b8);
            _eh_vector_destructor_iterator_(&local_168,0x10,1,FUN_1400048c0);
          }
          if (plVar13 != (longlong *)0x0) {
            LOCK();
            plVar12 = plVar13 + 1;
            lVar11 = *plVar12;
            *(int *)plVar12 = (int)*plVar12 + -1;
            UNLOCK();
            if ((int)lVar11 == 1) {
              (**(code **)*plVar13)(plVar13);
              LOCK();
              piVar1 = (int *)((longlong)plVar13 + 0xc);
              iVar8 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar8 == 1) {
                (**(code **)(*plVar13 + 8))(plVar13);
              }
            }
          }
          if (plVar14 != (longlong *)0x0) {
            LOCK();
            plVar13 = plVar14 + 1;
            lVar11 = *plVar13;
            *(int *)plVar13 = (int)*plVar13 + -1;
            UNLOCK();
            if ((int)lVar11 == 1) {
              (**(code **)*plVar14)(plVar14);
              LOCK();
              piVar1 = (int *)((longlong)plVar14 + 0xc);
              iVar8 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar8 == 1) {
                lVar11 = *plVar14;
                goto LAB_1400c71c8;
              }
            }
          }
          goto LAB_1400c71cc;
        }
        if (local_e8 != 0) {
          uVar9 = *(longlong *)(local_e8 + 0x60) - *(longlong *)(local_e8 + 0x58) >> 4;
          if (1 < uVar9) {
            puVar10 = (undefined8 *)((uVar9 - 2) * 0x10 + *(longlong *)(local_e8 + 0x58));
            if (puVar10[1] != 0) {
              LOCK();
              piVar1 = (int *)(puVar10[1] + 8);
              *piVar1 = *piVar1 + 1;
              UNLOCK();
            }
            plVar16 = (longlong *)*puVar10;
            plVar13 = (longlong *)puVar10[1];
            local_f8 = (longlong *)0x0;
            plStack_f0 = (longlong *)0x0;
            local_c8 = plVar16;
            plStack_c0 = plVar13;
            FUN_1400ad070(local_170 + 0x218,&local_f8,(int)plVar16[4]);
            plVar12 = local_f8;
            FUN_1400eff70(local_f8,&local_c8);
            if ((*(int *)(lVar11 + 0x24) == 10) && ((int)plVar16[5] == 2)) {
              local_b8 = (longlong *)0x0;
              plStack_b0 = (longlong *)0x0;
              local_a8 = (longlong *)0x0;
              local_178 = '\0';
              plVar15 = *(longlong **)(lVar11 + 0x58);
              local_98 = *(longlong **)(lVar11 + 0x60);
              if (plVar15 != local_98) {
                plVar12 = (longlong *)0x0;
                plVar17 = plVar14;
                do {
                  lVar3 = *plVar15;
                  plVar14 = local_b8;
                  if (*(int *)(lVar3 + 0x28) == 2) {
                    plVar14 = plVar17;
                    if (plVar12 == local_a8) {
                      FUN_1400207a0(&local_b8,plVar12,plVar15);
                      plVar12 = plStack_b0;
                    }
                    else {
                      *plVar12 = 0;
                      plVar12[1] = 0;
                      if (plVar15[1] != 0) {
                        LOCK();
                        piVar1 = (int *)(plVar15[1] + 8);
                        *piVar1 = *piVar1 + 1;
                        UNLOCK();
                      }
                      *plVar12 = *plVar15;
                      plVar12[1] = plVar15[1];
                      plStack_b0 = plStack_b0 + 2;
                      plVar12 = plStack_b0;
                    }
                  }
                  else {
                    for (; plVar14 != plVar12; plVar14 = plVar14 + 2) {
                      if ((longlong *)*plVar14 == plVar16) {
                        dVar6 = (double)(((float)*(int *)(*plVar14 + 0x4c) -
                                         (float)*(int *)(lVar11 + 0x4c)) /
                                        ((float)*(int *)(lVar3 + 0x4c) -
                                        (float)*(int *)(lVar11 + 0x4c)));
                        fVar19 = floorf((float)((double)*(int *)(lVar3 + 0x38) * dVar6 +
                                               (double)*(int *)(lVar11 + 0x38) * (dVar7 - dVar6)));
                        *(int *)(plVar16 + 7) = (int)fVar19;
                        fVar19 = floorf((float)((double)*(int *)(lVar11 + 0x3c) * (dVar7 - dVar6) +
                                               (double)*(int *)(*plVar15 + 0x3c) * dVar6));
                        *(int *)((longlong)plVar16 + 0x3c) = (int)fVar19;
                        local_178 = '\x01';
                        plVar12 = plStack_b0;
                        break;
                      }
                    }
                    plVar14 = local_b8;
                    if (local_b8 != plVar12) {
                      do {
                        FUN_1400206a0(plVar14);
                        plVar14 = plVar14 + 2;
                      } while (plVar14 != plVar12);
                      plStack_b0 = local_b8;
                      plVar12 = local_b8;
                    }
                    if (plVar15[1] != 0) {
                      LOCK();
                      piVar1 = (int *)(plVar15[1] + 8);
                      *piVar1 = *piVar1 + 1;
                      UNLOCK();
                      plVar12 = plStack_b0;
                    }
                    lVar11 = *plVar15;
                    plVar14 = (longlong *)plVar15[1];
                    local_e8 = lVar11;
                    plStack_e0 = plVar14;
                    if (plVar17 != (longlong *)0x0) {
                      LOCK();
                      plVar12 = plVar17 + 1;
                      lVar3 = *plVar12;
                      *(int *)plVar12 = (int)*plVar12 + -1;
                      UNLOCK();
                      if ((int)lVar3 == 1) {
                        (**(code **)*plVar17)(plVar17);
                        LOCK();
                        piVar1 = (int *)((longlong)plVar17 + 0xc);
                        iVar8 = *piVar1;
                        *piVar1 = *piVar1 + -1;
                        UNLOCK();
                        if (iVar8 == 1) {
                          (**(code **)(*plVar17 + 8))(plVar17);
                        }
                      }
                      plVar12 = plStack_b0;
                    }
                    if (local_178 != '\0') break;
                  }
                  plVar15 = plVar15 + 2;
                  plVar17 = plVar14;
                } while (plVar15 != local_98);
                plVar12 = local_f8;
              }
              FUN_1400201d0(&local_b8);
            }
            *(undefined4 *)(plVar16 + 5) = 5;
            FUN_1400f00e0(plVar12,&local_c8);
            plVar16 = plStack_f0;
            param_1 = local_170;
            lVar3 = *(longlong *)(local_170 + 400);
            if (plStack_f0 != (longlong *)0x0) {
              LOCK();
              *(int *)(plStack_f0 + 1) = (int)plStack_f0[1] + 1;
              UNLOCK();
            }
            local_98 = local_f8;
            plStack_90 = plStack_f0;
            if (((plVar12 != (longlong *)0x0) && (0 < *(int *)(lVar3 + 0x10))) &&
               ((char)plVar12[1] == '\0')) {
              *(undefined1 *)(plVar12 + 1) = 1;
              puVar10 = *(undefined8 **)(lVar3 + 0x30);
              if (puVar10 == *(undefined8 **)(lVar3 + 0x38)) {
                FUN_140020c00(lVar3 + 0x28,puVar10,&local_98);
              }
              else {
                *puVar10 = 0;
                puVar10[1] = 0;
                if (plStack_f0 != (longlong *)0x0) {
                  LOCK();
                  *(int *)(plStack_f0 + 1) = (int)plStack_f0[1] + 1;
                  UNLOCK();
                }
                *puVar10 = plVar12;
                puVar10[1] = plStack_f0;
                *(longlong *)(lVar3 + 0x30) = *(longlong *)(lVar3 + 0x30) + 0x10;
              }
            }
            plVar12 = plStack_90;
            if (plStack_90 != (longlong *)0x0) {
              LOCK();
              plVar15 = plStack_90 + 1;
              lVar3 = *plVar15;
              *(int *)plVar15 = (int)*plVar15 + -1;
              UNLOCK();
              if ((int)lVar3 == 1) {
                (**(code **)*plStack_90)(plStack_90);
                LOCK();
                piVar1 = (int *)((longlong)plVar12 + 0xc);
                iVar8 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar8 == 1) {
                  (**(code **)(*plVar12 + 8))(plVar12);
                }
              }
            }
            if (plVar16 != (longlong *)0x0) {
              LOCK();
              plVar12 = plVar16 + 1;
              lVar3 = *plVar12;
              *(int *)plVar12 = (int)*plVar12 + -1;
              UNLOCK();
              if ((int)lVar3 == 1) {
                (**(code **)*plVar16)(plVar16);
                LOCK();
                piVar1 = (int *)((longlong)plVar16 + 0xc);
                iVar8 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar8 == 1) {
                  (**(code **)(*plVar16 + 8))(plVar16);
                }
              }
            }
            if (plVar13 != (longlong *)0x0) {
              LOCK();
              plVar16 = plVar13 + 1;
              lVar3 = *plVar16;
              *(int *)plVar16 = (int)*plVar16 + -1;
              UNLOCK();
              if ((int)lVar3 == 1) {
                (**(code **)*plVar13)(plVar13);
                LOCK();
                piVar1 = (int *)((longlong)plVar13 + 0xc);
                iVar8 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar8 == 1) {
                  (**(code **)(*plVar13 + 8))(plVar13);
                }
              }
            }
            puVar10 = local_d8;
            goto LAB_1400c643f;
          }
        }
        if (plStack_e0 != (longlong *)0x0) {
          LOCK();
          plVar13 = plStack_e0 + 1;
          lVar11 = *plVar13;
          *(int *)plVar13 = (int)*plVar13 + -1;
          UNLOCK();
          if ((int)lVar11 == 1) {
            (**(code **)*plStack_e0)(plStack_e0);
            LOCK();
            piVar1 = (int *)((longlong)plVar14 + 0xc);
            iVar8 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar8 == 1) {
              (**(code **)(*plVar14 + 8))(plVar14);
            }
          }
        }
        if (plVar16 != (longlong *)0x0) {
          LOCK();
          plVar14 = plVar16 + 1;
          lVar11 = *plVar14;
          *(int *)plVar14 = (int)*plVar14 + -1;
          UNLOCK();
          if ((int)lVar11 == 1) {
            (**(code **)*plVar16)(plVar16);
            LOCK();
            piVar1 = (int *)((longlong)plVar16 + 0xc);
            iVar8 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar8 == 1) {
              (**(code **)(*plVar16 + 8))(plVar16);
            }
          }
        }
      }
      local_d8 = puVar10 + 2;
    } while (local_d8 != local_158);
  }
  return 1;
}


=== FUN_1400cf7a0 1400cf7a0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

ulonglong FUN_1400cf7a0(longlong param_1,undefined4 param_2,char param_3)

{
  int *piVar1;
  char cVar2;
  UINT UVar3;
  BOOL BVar4;
  undefined4 extraout_var;
  HANDLE hMem;
  LPVOID pvVar5;
  SIZE_T SVar6;
  undefined8 uVar7;
  longlong *plVar8;
  undefined4 extraout_var_00;
  ulonglong uVar9;
  int iVar10;
  longlong *plVar11;
  longlong *plVar12;
  undefined8 *puVar13;
  longlong lVar14;
  undefined8 *puVar15;
  longlong *plVar16;
  undefined1 auStack_198 [32];
  char local_178;
  longlong *local_170;
  longlong *local_168;
  longlong *local_158;
  longlong *local_150;
  longlong *local_148;
  longlong *plStack_140;
  undefined8 local_138;
  longlong *local_128;
  longlong *plStack_120;
  longlong *local_118;
  longlong *plStack_110;
  undefined8 local_108;
  undefined8 uStack_100;
  undefined8 local_f8;
  longlong *local_e8;
  longlong *plStack_e0;
  undefined8 local_d8;
  undefined8 uStack_d0;
  undefined8 local_c8;
  undefined8 local_c0;
  undefined8 local_b8;
  undefined8 uStack_b0;
  undefined8 local_a8;
  undefined8 uStack_a0;
  undefined8 local_98;
  undefined8 uStack_90;
  undefined8 local_88;
  longlong *plStack_80;
  undefined8 local_78;
  undefined8 uStack_70;
  undefined8 local_68;
  undefined8 uStack_60;
  ulonglong local_58;
  
  local_58 = DAT_1403f19c0 ^ (ulonglong)auStack_198;
  local_178 = param_3;
  UVar3 = RegisterClipboardFormatW(L"Margrete.ChuniChart.mgxc");
  BVar4 = IsClipboardFormatAvailable(UVar3);
  uVar9 = CONCAT44(extraout_var,BVar4);
  if (BVar4 != 0) {
    OpenClipboard((HWND)0x0);
    UVar3 = RegisterClipboardFormatW(L"Margrete.ChuniChart.mgxc");
    hMem = GetClipboardData(UVar3);
    if ((hMem != (HANDLE)0x0) && (pvVar5 = GlobalLock(hMem), pvVar5 != (LPVOID)0x0)) {
      SVar6 = GlobalSize(hMem);
      local_d8 = 0;
      uStack_d0 = 0;
      local_c8 = 0;
      local_c0 = 0;
      FUN_140003b50(&local_d8,pvVar5,SVar6 >> 1);
      GlobalUnlock(hMem);
      CloseClipboard();
      local_e8 = (longlong *)0x0;
      plStack_e0 = (longlong *)0x0;
      FUN_140034310(&local_e8);
      local_b8 = 0;
      uStack_b0 = 0;
      local_a8 = 0;
      uStack_a0 = 0;
      local_98 = 0;
      uStack_90 = 0;
      local_88 = 0;
      plStack_80 = (longlong *)0x0;
      local_78 = 0;
      uStack_70 = 0;
      local_68 = 0;
      uStack_60 = 0;
      uVar7 = FUN_1400034a0(&local_148,&local_d8);
      FUN_14005ce50(&local_b8,uVar7);
      plVar8 = plStack_e0;
      plVar16 = local_e8;
      if (plStack_e0 != (longlong *)0x0) {
        LOCK();
        *(int *)(plStack_e0 + 1) = (int)plStack_e0[1] + 1;
        UNLOCK();
      }
      local_128 = local_e8;
      plStack_120 = plStack_e0;
      cVar2 = FUN_14005cf00(&local_b8,&local_128,0);
      if (cVar2 == '\0') {
        uVar9 = 0;
      }
      else {
        if (plVar8 != (longlong *)0x0) {
          LOCK();
          *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
          UNLOCK();
          LOCK();
          *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
          UNLOCK();
        }
        local_168 = plVar16;
        local_118 = plVar16;
        plStack_110 = plVar8;
        local_108 = 0;
        uStack_100 = 0;
        local_f8 = 0;
        if (plVar8 != (longlong *)0x0) {
          LOCK();
          plVar16 = plVar8 + 1;
          lVar14 = *plVar16;
          *(int *)plVar16 = (int)*plVar16 + -1;
          UNLOCK();
          if ((int)lVar14 == 1) {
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
        if (((int)local_118[1] < 1) && (cVar2 = FUN_140063ba0(&local_118), cVar2 != '\0')) {
          FUN_140064720(&local_118);
        }
        plVar12 = local_168;
        FUN_140048200(local_168,param_2);
        cVar2 = local_178;
        plVar16 = (longlong *)plVar12[0x65];
        local_170 = (longlong *)plVar12[0x66];
        if (plVar16 != local_170) {
          do {
            if (cVar2 != '\0') {
              lVar14 = *plVar16;
              *(int *)(lVar14 + 0x38) = (0x10 - *(int *)(lVar14 + 0x3c)) - *(int *)(lVar14 + 0x38);
              iVar10 = *(int *)(lVar14 + 0x2c);
              switch(iVar10) {
              case 5:
              case 7:
              case 9:
              case 0xb:
                iVar10 = iVar10 + 1;
                break;
              case 6:
              case 8:
              case 10:
              case 0xc:
                iVar10 = iVar10 + -1;
                break;
              default:
                goto switchD_1400cfa07_default;
              }
              *(int *)(lVar14 + 0x2c) = iVar10;
switchD_1400cfa07_default:
              puVar15 = *(undefined8 **)(lVar14 + 0x60);
              puVar13 = *(undefined8 **)(lVar14 + 0x58);
              if (puVar13 != puVar15) {
                do {
                  FUN_140047ed0(*puVar13,1);
                  puVar13 = puVar13 + 2;
                } while (puVar13 != puVar15);
              }
            }
            uVar7 = *(undefined8 *)(param_1 + 0x180);
            if (plVar16[1] != 0) {
              LOCK();
              piVar1 = (int *)(plVar16[1] + 8);
              *piVar1 = *piVar1 + 1;
              UNLOCK();
            }
            local_128 = (longlong *)*plVar16;
            plStack_120 = (longlong *)plVar16[1];
            local_148 = (longlong *)0x0;
            plStack_140 = (longlong *)0x0;
            local_138 = 0;
            FUN_1400adcc0(&local_148,1);
            *local_148 = 0;
            local_148[1] = 0;
            if (plStack_120 != (longlong *)0x0) {
              LOCK();
              *(int *)((longlong)plStack_120 + 8) = *(int *)((longlong)plStack_120 + 8) + 1;
              UNLOCK();
            }
            *local_148 = (longlong)local_128;
            local_148[1] = (longlong)plStack_120;
            plStack_140 = local_148 + 2;
            FUN_140048f50(uVar7,&local_148);
            FUN_1400201d0(&local_148);
            _eh_vector_destructor_iterator_(&local_128,0x10,1,FUN_1400048c0);
            FUN_140048150(*(undefined8 *)(param_1 + 0x180),plVar16);
            lVar14 = *(longlong *)(param_1 + 0x180);
            iVar10 = *(int *)(lVar14 + 0x418) + 1;
            *(int *)(lVar14 + 0x418) = iVar10;
            *(int *)(*plVar16 + 0x20) = iVar10;
            plVar8 = (longlong *)(lVar14 + 0x328);
            if (*plVar16 != 0) {
              plVar8 = (longlong *)(*plVar16 + 0x58);
            }
            plVar12 = (longlong *)plVar8[1];
            plVar8 = (longlong *)*plVar8;
            if (plVar8 != plVar12) {
              do {
                *(int *)(lVar14 + 0x418) = *(int *)(lVar14 + 0x418) + 1;
                *(undefined4 *)(*plVar8 + 0x20) = *(undefined4 *)(lVar14 + 0x418);
                FUN_14004a8b0(lVar14,plVar8);
                plVar8 = plVar8 + 2;
              } while (plVar8 != plVar12);
            }
            plVar8 = (longlong *)FUN_1400f3188(0x40);
            if (plVar8 == (longlong *)0x0) {
              plVar8 = (longlong *)0x0;
            }
            else {
              *plVar8 = 0;
              plVar8[1] = 0;
              *(undefined4 *)(plVar8 + 1) = 1;
              *(undefined4 *)((longlong)plVar8 + 0xc) = 1;
              *plVar8 = (longlong)std::_Ref_count_obj2<UndoActionNoteInsert>::vftable;
              plVar8[2] = 0;
              plVar8[3] = 0;
              plVar8[4] = 0;
              plVar8[5] = 0;
              plVar8[6] = 0;
              plVar8[7] = 0;
              *(undefined1 *)(plVar8 + 3) = 0;
              plVar8[2] = (longlong)UndoActionNoteInsert::vftable;
              plVar8[4] = 0;
              plVar8[5] = 0;
              plVar8[6] = 0;
              plVar8[7] = 0;
            }
            plVar12 = plVar8 + 2;
            local_128 = plVar12;
            plStack_120 = plVar8;
            FUN_1400f01f0(plVar12,plVar16);
            lVar14 = *(longlong *)(param_1 + 400);
            if (plVar8 != (longlong *)0x0) {
              LOCK();
              *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
              UNLOCK();
            }
            local_158 = plVar12;
            local_150 = plVar8;
            if (((plVar12 != (longlong *)0x0) && (0 < *(int *)(lVar14 + 0x10))) &&
               ((char)plVar8[3] == '\0')) {
              *(undefined1 *)(plVar8 + 3) = 1;
              puVar15 = *(undefined8 **)(lVar14 + 0x30);
              if (puVar15 == *(undefined8 **)(lVar14 + 0x38)) {
                FUN_140020c00(lVar14 + 0x28,puVar15,&local_158);
              }
              else {
                *puVar15 = 0;
                puVar15[1] = 0;
                if (plVar8 != (longlong *)0x0) {
                  LOCK();
                  *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
                  UNLOCK();
                }
                *puVar15 = plVar12;
                puVar15[1] = plVar8;
                *(longlong *)(lVar14 + 0x30) = *(longlong *)(lVar14 + 0x30) + 0x10;
              }
            }
            plVar12 = local_150;
            if (local_150 != (longlong *)0x0) {
              LOCK();
              plVar11 = local_150 + 1;
              lVar14 = *plVar11;
              *(int *)plVar11 = (int)*plVar11 + -1;
              UNLOCK();
              if ((int)lVar14 == 1) {
                (**(code **)*local_150)(local_150);
                LOCK();
                piVar1 = (int *)((longlong)plVar12 + 0xc);
                iVar10 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar10 == 1) {
                  (**(code **)(*plVar12 + 8))(plVar12);
                }
              }
            }
            if (plVar8 != (longlong *)0x0) {
              LOCK();
              plVar12 = plVar8 + 1;
              lVar14 = *plVar12;
              *(int *)plVar12 = (int)*plVar12 + -1;
              UNLOCK();
              if ((int)lVar14 == 1) {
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
            plVar16 = plVar16 + 2;
          } while (plVar16 != local_170);
          plVar12 = local_168;
          plVar8 = plStack_e0;
        }
        plVar16 = (longlong *)plVar12[0x6c];
        for (plVar11 = (longlong *)plVar12[0x6b]; plVar11 != plVar16; plVar11 = plVar11 + 2) {
          FUN_1400c7d40(param_1,*(undefined4 *)(*plVar11 + 0x20),*(undefined8 *)(*plVar11 + 0x28));
        }
        plVar16 = (longlong *)plVar12[0x72];
        for (plVar11 = (longlong *)plVar12[0x71]; plVar11 != plVar16; plVar11 = plVar11 + 2) {
          FUN_1400c8b40(param_1,*(undefined4 *)(*plVar11 + 0x20),*(undefined8 *)(*plVar11 + 0x28));
        }
        plVar16 = (longlong *)plVar12[0x69];
        for (plVar12 = (longlong *)plVar12[0x68]; plVar12 != plVar16; plVar12 = plVar12 + 2) {
          FUN_1400c8780(param_1,*(undefined4 *)(*plVar12 + 0x20),*(undefined8 *)(*plVar12 + 0x28),
                        DAT_1404066d4);
        }
        uVar9 = 1;
        FUN_140064840(&local_108);
        plVar16 = plStack_110;
        if (plStack_110 != (longlong *)0x0) {
          LOCK();
          plVar12 = plStack_110 + 1;
          lVar14 = *plVar12;
          *(int *)plVar12 = (int)*plVar12 + -1;
          UNLOCK();
          if ((int)lVar14 == 1) {
            (**(code **)*plStack_110)(plStack_110);
            LOCK();
            piVar1 = (int *)((longlong)plVar16 + 0xc);
            iVar10 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar10 == 1) {
              (**(code **)(*plVar16 + 8))(plVar16);
            }
          }
        }
      }
      FUN_1400201d0(&uStack_70);
      plVar16 = plStack_80;
      if (plStack_80 != (longlong *)0x0) {
        LOCK();
        plVar12 = plStack_80 + 1;
        lVar14 = *plVar12;
        *(int *)plVar12 = (int)*plVar12 + -1;
        UNLOCK();
        if ((int)lVar14 == 1) {
          (**(code **)*plStack_80)(plStack_80);
          LOCK();
          piVar1 = (int *)((longlong)plVar16 + 0xc);
          iVar10 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar10 == 1) {
            (**(code **)(*plVar16 + 8))(plVar16);
          }
        }
      }
      FUN_140002a40(&local_a8);
      if (plVar8 != (longlong *)0x0) {
        LOCK();
        plVar16 = plVar8 + 1;
        lVar14 = *plVar16;
        *(int *)plVar16 = (int)*plVar16 + -1;
        UNLOCK();
        if ((int)lVar14 == 1) {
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
      FUN_140002a40(&local_d8);
      return uVar9;
    }
    BVar4 = CloseClipboard();
    uVar9 = CONCAT44(extraout_var_00,BVar4);
  }
  return uVar9 & 0xffffffffffffff00;
}


=== FUN_1400c7be0 1400c7be0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400c7be0(longlong param_1,longlong *param_2,undefined4 param_3)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  longlong lVar6;
  longlong *plVar7;
  undefined1 auStack_68 [32];
  undefined4 local_48;
  undefined4 uStack_44;
  undefined4 uStack_40;
  undefined4 uStack_3c;
  undefined8 local_38;
  undefined8 uStack_30;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  local_38 = 0;
  uStack_30 = (longlong *)0x0;
  FUN_1400ad070(param_1 + 0x218,&local_38,*(undefined4 *)(*param_2 + 0x20));
  lVar6 = local_38;
  FUN_1400eff70(local_38,param_2);
  *(undefined4 *)(*param_2 + 0x50) = param_3;
  FUN_1400f00e0(lVar6,param_2);
  plVar7 = uStack_30;
  lVar4 = *(longlong *)(param_1 + 400);
  if (uStack_30 != (longlong *)0x0) {
    LOCK();
    *(int *)(uStack_30 + 1) = (int)uStack_30[1] + 1;
    UNLOCK();
  }
  local_48 = (undefined4)local_38;
  uStack_44 = local_38._4_4_;
  uStack_40 = (undefined4)uStack_30;
  uStack_3c = uStack_30._4_4_;
  if (((lVar6 != 0) && (0 < *(int *)(lVar4 + 0x10))) && (*(char *)(lVar6 + 8) == '\0')) {
    *(undefined1 *)(lVar6 + 8) = 1;
    plVar5 = *(longlong **)(lVar4 + 0x30);
    if (plVar5 == *(longlong **)(lVar4 + 0x38)) {
      FUN_140020c00(lVar4 + 0x28,plVar5,&local_48);
    }
    else {
      *plVar5 = 0;
      plVar5[1] = 0;
      if (uStack_30 != (longlong *)0x0) {
        LOCK();
        *(int *)(uStack_30 + 1) = (int)uStack_30[1] + 1;
        UNLOCK();
      }
      *plVar5 = lVar6;
      plVar5[1] = (longlong)uStack_30;
      *(longlong *)(lVar4 + 0x30) = *(longlong *)(lVar4 + 0x30) + 0x10;
    }
  }
  plVar5 = (longlong *)CONCAT44(uStack_3c,uStack_40);
  if (plVar5 != (longlong *)0x0) {
    LOCK();
    plVar1 = plVar5 + 1;
    lVar4 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar5)(plVar5);
      LOCK();
      piVar2 = (int *)((longlong)plVar5 + 0xc);
      iVar3 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar5 + 8))(plVar5);
      }
    }
  }
  if (plVar7 != (longlong *)0x0) {
    LOCK();
    plVar5 = plVar7 + 1;
    lVar4 = *plVar5;
    *(int *)plVar5 = (int)*plVar5 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar7)(plVar7);
      LOCK();
      piVar2 = (int *)((longlong)plVar7 + 0xc);
      iVar3 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar7 + 8))(plVar7);
      }
    }
  }
  return 1;
}


=== FUN_14000e560 14000e560

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_14000e560(longlong *param_1,longlong param_2)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong lVar4;
  undefined8 *puVar5;
  longlong *plVar6;
  char cVar7;
  undefined8 uVar8;
  undefined8 *puVar9;
  undefined1 auStack_58 [32];
  undefined8 local_38;
  longlong *plStack_30;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_58;
  lVar4 = *param_1;
  if (*(char *)(*(int *)(lVar4 + 0x24) + param_2) == '\0') {
LAB_14000e655:
    uVar8 = 0;
  }
  else {
    puVar5 = *(undefined8 **)(lVar4 + 0x60);
    for (puVar9 = *(undefined8 **)(lVar4 + 0x58); puVar9 != puVar5; puVar9 = puVar9 + 2) {
      if (puVar9[1] != 0) {
        LOCK();
        piVar1 = (int *)(puVar9[1] + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      local_38 = *puVar9;
      plStack_30 = (longlong *)puVar9[1];
      cVar7 = FUN_14000e560(&local_38,param_2);
      plVar6 = plStack_30;
      if (cVar7 == '\0') {
        if (plStack_30 != (longlong *)0x0) {
          LOCK();
          plVar2 = plStack_30 + 1;
          lVar4 = *plVar2;
          *(int *)plVar2 = (int)*plVar2 + -1;
          UNLOCK();
          if ((int)lVar4 == 1) {
            (**(code **)*plStack_30)(plStack_30);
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
        goto LAB_14000e655;
      }
      if (plStack_30 != (longlong *)0x0) {
        LOCK();
        plVar2 = plStack_30 + 1;
        lVar4 = *plVar2;
        *(int *)plVar2 = (int)*plVar2 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*plStack_30)(plStack_30);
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
    }
    uVar8 = 1;
  }
  return uVar8;
}


=== FUN_1400df670 1400df670

void FUN_1400df670(undefined8 *param_1,longlong param_2)

{
  int *piVar1;
  longlong lVar2;
  undefined8 *puVar3;
  
  lVar2 = *(longlong *)(param_2 + 0xf8);
  puVar3 = *(undefined8 **)(lVar2 + 0xf8);
  if (puVar3 == *(undefined8 **)(lVar2 + 0x100)) {
    FUN_1400209b0();
    return;
  }
  *puVar3 = 0;
  puVar3[1] = 0;
  if (param_1[1] != 0) {
    LOCK();
    piVar1 = (int *)(param_1[1] + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  *puVar3 = *param_1;
  puVar3[1] = param_1[1];
  *(longlong *)(lVar2 + 0xf8) = *(longlong *)(lVar2 + 0xf8) + 0x10;
  return;
}


=== FUN_1400f0560 1400f0560

undefined8 FUN_1400f0560(longlong *param_1)

{
  undefined8 *puVar1;
  uint uVar2;
  longlong lVar3;
  longlong lVar4;
  
  lVar4 = param_1[8];
  if (((ulonglong)(param_1[9] - lVar4 >> 5) <= (ulonglong)*(uint *)((longlong)param_1 + 0x14)) ||
     (*param_1 == 0)) {
    return 0;
  }
  uVar2 = *(uint *)((longlong)param_1 + 0x14) + 1;
  *(uint *)((longlong)param_1 + 0x14) = uVar2;
  lVar4 = ((param_1[9] - lVar4 >> 5) - (ulonglong)uVar2) * 0x20 + lVar4;
  lVar3 = *(longlong *)(lVar4 + 0x10);
  if (lVar3 != *(longlong *)(lVar4 + 8)) {
    do {
      puVar1 = (undefined8 *)(lVar3 + -0x10);
      lVar3 = lVar3 + -0x10;
      (**(code **)(*(longlong *)*puVar1 + 8))((longlong *)*puVar1,*param_1);
    } while (lVar3 != *(longlong *)(lVar4 + 8));
  }
  FUN_1400f0770(param_1);
  return 1;
}


=== FUN_1400f0600 1400f0600

undefined8 FUN_1400f0600(longlong *param_1)

{
  uint uVar1;
  undefined8 *puVar2;
  longlong lVar3;
  
  if ((*(int *)((longlong)param_1 + 0x14) == 0) || (*param_1 == 0)) {
    return 0;
  }
  uVar1 = *(int *)((longlong)param_1 + 0x14) - 1;
  *(uint *)((longlong)param_1 + 0x14) = uVar1;
  lVar3 = ((param_1[9] - param_1[8] >> 5) - (ulonglong)uVar1) * 0x20 + param_1[8];
  puVar2 = *(undefined8 **)(lVar3 + -0x18);
  if (puVar2 != *(undefined8 **)(lVar3 + -0x10)) {
    do {
      (**(code **)(*(longlong *)*puVar2 + 0x10))((longlong *)*puVar2,*param_1);
      puVar2 = puVar2 + 2;
    } while (puVar2 != *(undefined8 **)(lVar3 + -0x10));
  }
  FUN_1400f0770(param_1);
  return 1;
}


=== FUN_1400cfeb0 1400cfeb0

undefined1 FUN_1400cfeb0(longlong param_1)

{
  longlong lVar1;
  char cVar2;
  
  if (*(longlong *)(*(longlong *)(param_1 + 400) + 0x30) -
      *(longlong *)(*(longlong *)(param_1 + 400) + 0x28) >> 4 != 0) {
    FUN_1401643b8(param_1,0,0x7002,0);
  }
  cVar2 = FUN_1400f02d0(*(undefined8 *)(param_1 + 400));
  if (cVar2 == '\0') {
    return 0;
  }
  lVar1 = *(longlong *)(param_1 + 0x218);
  FUN_14006ed30(param_1 + 0x218,param_1 + 0x218,*(undefined8 *)(lVar1 + 8));
  *(longlong *)(lVar1 + 8) = lVar1;
  *(longlong *)lVar1 = lVar1;
  *(longlong *)(lVar1 + 0x10) = lVar1;
  *(undefined8 *)(param_1 + 0x220) = 0;
  FUN_1400c30f0(param_1 + 0x228);
  FUN_14004a460(*(undefined8 *)(param_1 + 0x180));
  return 1;
}


=== FUN_140048f50 140048f50

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_140048f50(longlong param_1,longlong *param_2)

{
  longlong lVar1;
  double dVar2;
  undefined1 auVar3 [16];
  undefined1 auVar4 [16];
  float fVar5;
  uint uVar6;
  uint3 uVar7;
  double *pdVar8;
  undefined8 *puVar9;
  longlong *plVar10;
  ulonglong uVar11;
  int iVar12;
  longlong *plVar13;
  int *piVar14;
  int *piVar15;
  int **ppiVar16;
  int iVar17;
  int iVar18;
  longlong *plVar19;
  longlong lVar20;
  longlong lVar21;
  uint uVar22;
  uint uVar23;
  longlong lVar24;
  float fVar25;
  float fVar26;
  float fVar27;
  float fVar28;
  float fVar29;
  float fVar30;
  float fVar31;
  double dVar32;
  double dVar33;
  double dVar34;
  float fVar35;
  undefined4 uVar36;
  undefined4 uVar37;
  double dVar38;
  double dVar39;
  double dVar40;
  double dVar41;
  double dVar42;
  undefined4 uVar43;
  undefined4 uVar44;
  undefined1 auStack_3a8 [32];
  longlong *local_388;
  int *local_380;
  uint local_378;
  uint local_374;
  int local_370;
  int local_36c;
  int local_368;
  double *local_360;
  double *local_358;
  double *local_350;
  longlong *local_348;
  longlong *local_340;
  double local_338;
  double local_330;
  longlong local_328;
  longlong *local_320;
  double local_318;
  double local_310;
  double local_308;
  double local_300;
  double local_2f8;
  double local_2f0;
  double local_2e8;
  double local_2e0;
  double local_2d8;
  double local_2d0;
  double local_2c8;
  double local_2c0;
  double local_2b8 [2];
  int *local_2a8;
  int *piStack_2a0;
  int *local_298;
  longlong *local_290;
  longlong *plStack_288;
  longlong *local_280;
  undefined4 local_278;
  float fStack_274;
  float fStack_270;
  float fStack_26c;
  undefined8 local_268;
  undefined4 uStack_260;
  uint uStack_25c;
  int local_258;
  double *local_250;
  double *pdStack_248;
  double *local_240;
  double *local_238;
  double *pdStack_230;
  double *local_228;
  double *local_220;
  double *pdStack_218;
  double *local_210;
  longlong *local_208;
  longlong *plStack_200;
  longlong *local_1f8;
  undefined8 local_1f0;
  undefined8 uStack_1e8;
  double *local_1e0;
  undefined4 uStack_1d8;
  uint uStack_1d4;
  int local_1d0;
  double local_1c8;
  double local_1c0;
  longlong local_1b8;
  undefined8 uStack_1b0;
  longlong local_1a8;
  undefined8 uStack_1a0;
  undefined8 local_198;
  longlong lStack_190;
  undefined8 local_188;
  longlong lStack_180;
  longlong local_178;
  undefined8 uStack_170;
  longlong local_168;
  undefined8 uStack_160;
  undefined8 local_158;
  longlong lStack_150;
  undefined8 local_148;
  longlong lStack_140;
  double local_138 [2];
  longlong local_128;
  undefined8 uStack_120;
  longlong local_118;
  undefined8 uStack_110;
  undefined8 local_108;
  longlong lStack_100;
  undefined8 local_f8;
  longlong lStack_f0;
  ulonglong local_e8;
  
  local_e8 = DAT_1403f19c0 ^ (ulonglong)auStack_3a8;
  uVar22 = 0;
  local_374 = 0;
  uVar23 = -(uint)(*(char *)(param_1 + 0xc) != '\0') & 0xfffffff0;
  local_370 = 0x20;
  if (*(char *)(param_1 + 0xc) == '\0') {
    local_370 = 0x10;
  }
  local_290 = (longlong *)0x0;
  plStack_288 = (longlong *)0x0;
  local_280 = (longlong *)0x0;
  local_2a8 = (int *)0x0;
  piStack_2a0 = (int *)0x0;
  local_298 = (int *)0x0;
  local_208 = (longlong *)0x0;
  plStack_200 = (longlong *)0x0;
  local_1f8 = (longlong *)0x0;
  local_220 = (double *)0x0;
  pdStack_218 = (double *)0x0;
  local_210 = (double *)0x0;
  local_238 = (double *)0x0;
  pdStack_230 = (double *)0x0;
  local_228 = (double *)0x0;
  local_250 = (double *)0x0;
  pdStack_248 = (double *)0x0;
  local_240 = (double *)0x0;
  local_340 = (longlong *)*param_2;
  local_320 = (longlong *)param_2[1];
  local_378 = uVar23;
  local_328 = param_1;
  if (local_340 != local_320) {
    uVar43 = (undefined4)DAT_140398660;
    uVar44 = (undefined4)((ulonglong)DAT_140398660 >> 0x20);
    uVar36 = (undefined4)DAT_140398618;
    uVar37 = (undefined4)((ulonglong)DAT_140398618 >> 0x20);
    fVar35 = DAT_1403985ec;
    dVar39 = DAT_140398678;
    do {
      plVar19 = local_340;
      lVar24 = *local_340;
      if (((*(int *)(lVar24 + 0x28) == 1) || (*(int *)(lVar24 + 0x24) == 6)) ||
         (*(int *)(lVar24 + 0x24) - 9U < 2)) {
        iVar17 = *(int *)(lVar24 + 0x24);
        uVar7 = uStack_25c._1_3_;
        if ((iVar17 == 6) || (iVar17 == 9)) {
          if (local_2a8 != piStack_2a0) {
            piStack_2a0 = local_2a8;
          }
          local_268 = 0;
          uStack_260 = 0;
          lVar24 = *local_340;
          local_278 = *(undefined4 *)(lVar24 + 0x4c);
          fStack_274 = (float)*(int *)(lVar24 + 0x38) * fVar35;
          fStack_270 = (float)(*(int *)(lVar24 + 0x3c) + *(int *)(lVar24 + 0x38)) * fVar35;
          fStack_26c = (float)*(int *)(lVar24 + 0x40) * fVar35;
          uStack_25c = (uint)uStack_25c._1_3_ << 8;
          local_258 = *(int *)(lVar24 + 0x50);
          if (piStack_2a0 == local_298) {
            FUN_14004e850(&local_2a8,piStack_2a0,&local_278);
          }
          else {
            *(ulonglong *)piStack_2a0 = CONCAT44(fStack_274,local_278);
            *(ulonglong *)(piStack_2a0 + 2) = CONCAT44(fStack_26c,fStack_270);
            auVar3._12_4_ = uStack_25c;
            auVar3._0_12_ = ZEXT812(0);
            *(undefined1 (*) [16])(piStack_2a0 + 4) = auVar3;
            piStack_2a0[8] = local_258;
            piStack_2a0 = piStack_2a0 + 9;
          }
          plVar10 = plStack_288;
          plVar13 = local_290;
          if (local_290 != plStack_288) {
            do {
              FUN_1400206a0(plVar13);
              plVar13 = plVar13 + 2;
            } while (plVar13 != plVar10);
            plStack_288 = local_290;
          }
          if (plStack_288 == local_280) {
            FUN_1400207a0(&local_290,plStack_288,plVar19);
          }
          else {
            *plStack_288 = 0;
            plStack_288[1] = 0;
            if (plVar19[1] != 0) {
              LOCK();
              piVar14 = (int *)(plVar19[1] + 8);
              *piVar14 = *piVar14 + 1;
              UNLOCK();
            }
            *plStack_288 = *plVar19;
            plStack_288[1] = plVar19[1];
            plStack_288 = plStack_288 + 2;
          }
          local_388 = *(longlong **)(*plVar19 + 0x58);
          plVar19 = *(longlong **)(*plVar19 + 0x60);
          local_348 = plVar19;
          if (local_388 != plVar19) {
            do {
              plVar13 = plStack_288;
              plVar10 = local_388;
              iVar17 = 0;
              if (*(int *)(*local_388 + 0x28) != 4) {
                if (1 < (ulonglong)((longlong)plStack_288 - (longlong)local_290 >> 4)) {
                  if (local_220 != pdStack_218) {
                    pdStack_218 = local_220;
                  }
                  if (local_238 != pdStack_230) {
                    pdStack_230 = local_238;
                  }
                  if (local_250 != pdStack_248) {
                    pdStack_248 = local_250;
                  }
                  dVar42 = (double)*(int *)(*local_290 + 0x4c);
                  iVar18 = *(int *)(*local_290 + 0x3c);
                  iVar12 = *(int *)(*local_388 + 0x3c);
                  dVar41 = (double)*(int *)(*local_388 + 0x4c) - dVar42;
                  plVar19 = local_290;
                  if (local_290 != plStack_288) {
                    do {
                      lVar24 = *plVar19;
                      dVar2 = ((double)*(int *)(lVar24 + 0x4c) - dVar42) / dVar41;
                      dVar38 = ((dVar39 - dVar2) * (double)iVar18 + dVar2 * (double)iVar12) *
                               (double)CONCAT44(uVar44,uVar43);
                      local_318 = ((double)*(int *)(lVar24 + 0x3c) * (double)CONCAT44(uVar44,uVar43)
                                  + (double)*(int *)(lVar24 + 0x38)) - dVar38;
                      local_310 = dVar2;
                      if (pdStack_218 == local_210) {
                        FUN_14003cb70(&local_220,local_318,&local_318);
                      }
                      else {
                        *pdStack_218 = local_318;
                        pdStack_218[1] = dVar2;
                        pdStack_218 = pdStack_218 + 2;
                      }
                      local_308 = (double)*(int *)(*plVar19 + 0x3c) *
                                  (double)CONCAT44(uVar44,uVar43) +
                                  (double)*(int *)(*plVar19 + 0x38) + dVar38;
                      local_300 = dVar2;
                      if (pdStack_230 == local_228) {
                        FUN_14003cb70(&local_238,pdStack_230,&local_308);
                      }
                      else {
                        *pdStack_230 = local_308;
                        pdStack_230[1] = dVar2;
                        pdStack_230 = pdStack_230 + 2;
                      }
                      local_2f8 = (double)*(int *)(*plVar19 + 0x40);
                      local_2f0 = dVar2;
                      if (pdStack_248 == local_240) {
                        FUN_14003cb70(&local_250,pdStack_248,&local_2f8);
                      }
                      else {
                        *pdStack_248 = local_2f8;
                        pdStack_248[1] = dVar2;
                        pdStack_248 = pdStack_248 + 2;
                      }
                      plVar19 = plVar19 + 2;
                    } while (plVar19 != plVar13);
                    uVar36 = (undefined4)DAT_140398618;
                    uVar37 = (undefined4)((ulonglong)DAT_140398618 >> 0x20);
                  }
                  local_2e8 = (double)*(int *)(*plVar10 + 0x38);
                  local_2e0 = dVar39;
                  if (pdStack_218 == local_210) {
                    FUN_14003cb70(&local_220,pdStack_218,&local_2e8);
                  }
                  else {
                    *pdStack_218 = local_2e8;
                    pdStack_218[1] = 1.0;
                    pdStack_218 = pdStack_218 + 2;
                  }
                  local_2d8 = (double)(*(int *)(*plVar10 + 0x3c) + *(int *)(*plVar10 + 0x38));
                  local_2d0 = dVar39;
                  if (pdStack_230 == local_228) {
                    FUN_14003cb70(&local_238,pdStack_230,&local_2d8);
                  }
                  else {
                    *pdStack_230 = local_2d8;
                    pdStack_230[1] = 1.0;
                    pdStack_230 = pdStack_230 + 2;
                  }
                  local_2c8 = (double)*(int *)(*plVar10 + 0x40);
                  local_2c0 = dVar39;
                  if (pdStack_248 == local_240) {
                    FUN_14003cb70(&local_250,pdStack_248,&local_2c8);
                  }
                  else {
                    *pdStack_248 = local_2c8;
                    pdStack_248[1] = 1.0;
                    pdStack_248 = pdStack_248 + 2;
                  }
                  local_350 = local_210;
                  local_358 = pdStack_218;
                  local_360 = local_220;
                  local_128 = 0;
                  uStack_120 = 0;
                  local_118 = 0;
                  uStack_110 = 0;
                  local_108 = 0;
                  lStack_100 = 0;
                  local_f8 = 0;
                  lStack_f0 = 0;
                  local_210 = (double *)0x0;
                  pdStack_218 = (double *)0x0;
                  local_220 = (double *)0x0;
                  FUN_140008f00(&local_128,&local_360);
                  local_1e0 = local_228;
                  uStack_1e8 = pdStack_230;
                  local_1f0 = local_238;
                  local_178 = 0;
                  uStack_170 = 0;
                  local_168 = 0;
                  uStack_160 = 0;
                  local_158 = 0;
                  lStack_150 = 0;
                  local_148 = 0;
                  lStack_140 = 0;
                  local_228 = (double *)0x0;
                  pdStack_230 = (double *)0x0;
                  local_238 = (double *)0x0;
                  FUN_140008f00(&local_178,&local_1f0);
                  local_350 = local_240;
                  local_358 = pdStack_248;
                  local_360 = local_250;
                  local_1b8 = 0;
                  uStack_1b0 = 0;
                  local_1a8 = 0;
                  uStack_1a0 = 0;
                  local_198 = 0;
                  lStack_190 = 0;
                  local_188 = 0;
                  lStack_180 = 0;
                  local_240 = (double *)0x0;
                  pdStack_248 = (double *)0x0;
                  local_250 = (double *)0x0;
                  FUN_140008f00(&local_1b8,&local_360);
                  uVar6 = _UNK_140398984;
                  uVar22 = _DAT_140398980;
                  dVar2 = DAT_140398638;
                  dVar39 = DAT_140398630;
                  lVar24 = ((longlong)piStack_2a0 - (longlong)local_2a8) / 0x24 + -1;
                  iVar18 = 0;
                  dVar40 = (double)local_370;
                  dVar38 = (double)(int)uVar23;
                  local_338 = dVar38;
                  local_330 = dVar38;
                  do {
                    uVar36 = SUB84((double)iVar18 * (double)CONCAT44(uVar37,uVar36),0);
                    FUN_140008fe0(&local_128,&local_1c8,uVar36);
                    FUN_140008fe0(&local_178,local_138,uVar36);
                    pdVar8 = &local_338;
                    if (dVar38 <= local_1c8) {
                      pdVar8 = &local_1c8;
                    }
                    dVar33 = dVar40;
                    if (*pdVar8 <= dVar40) {
                      dVar33 = *pdVar8;
                    }
                    pdVar8 = &local_330;
                    if (dVar38 <= local_138[0]) {
                      pdVar8 = local_138;
                    }
                    dVar34 = dVar40;
                    if (*pdVar8 <= dVar40) {
                      dVar34 = *pdVar8;
                    }
                    dVar32 = (double)FUN_1402a8ee4();
                    if ((double)CONCAT44((uint)((ulonglong)(dVar33 - dVar32) >> 0x20) & uVar6,
                                         SUB84(dVar33 - dVar32,0) & uVar22) <= dVar39) {
                      dVar33 = (double)FUN_1402a8ee4();
                      if ((double)CONCAT44((uint)((ulonglong)(dVar34 - dVar33) >> 0x20) & uVar6,
                                           SUB84(dVar34 - dVar33,0) & uVar22) <= dVar39) {
                        dVar33 = (double)FUN_1402a8ee4();
                        dVar34 = (double)FUN_1402a8ee4();
                        local_1e0 = (double *)0x0;
                        uStack_1d8 = 0;
                        iVar12 = (int)(local_1c0 * dVar41 + dVar42);
                        local_1f0 = (double *)CONCAT44(local_1f0._4_4_,iVar12);
                        if (((iVar17 < iVar12) && (iVar12 != *(int *)(*local_290 + 0x4c))) &&
                           (iVar12 != *(int *)(*plVar10 + 0x4c))) {
                          FUN_140008fe0(&local_1b8,local_2b8,uVar36);
                          uVar23 = uStack_1d4;
                          local_1f0 = (double *)
                                      CONCAT44((float)(dVar33 * dVar2),(undefined4)local_1f0);
                          uStack_1e8 = (double *)
                                       CONCAT44((float)(local_2b8[0] * dVar2),
                                                (float)(dVar34 * dVar2));
                          uStack_1d4 = uStack_1d4 & 0xffffff00;
                          local_1d0 = *(int *)(*local_290 + 0x50);
                          if (piStack_2a0 == local_298) {
                            FUN_14004e850(&local_2a8,piStack_2a0,&local_1f0);
                          }
                          else {
                            *(double **)piStack_2a0 = local_1f0;
                            *(double **)(piStack_2a0 + 2) = uStack_1e8;
                            *(double **)(piStack_2a0 + 4) = local_1e0;
                            *(ulonglong *)(piStack_2a0 + 6) =
                                 CONCAT44(uVar23,uStack_1d8) & 0xffffff00ffffffff;
                            piStack_2a0[8] = local_1d0;
                            piStack_2a0 = piStack_2a0 + 9;
                          }
                          iVar17 = iVar12;
                        }
                      }
                    }
                    fVar5 = DAT_140398780;
                    fVar35 = DAT_140398758;
                    iVar18 = iVar18 + 1;
                    uVar36 = (undefined4)DAT_140398618;
                    uVar37 = (undefined4)((ulonglong)DAT_140398618 >> 0x20);
                  } while (iVar18 < 0x400);
                  uVar43 = (undefined4)DAT_140398660;
                  uVar44 = (undefined4)((ulonglong)DAT_140398660 >> 0x20);
                  local_380 = (int *)(lVar24 * 9);
                  piVar14 = local_2a8 + lVar24 * 9 + 9;
                  if (piVar14 != piStack_2a0) {
                    do {
                      fVar25 = (float)FUN_1402ad884((float)piVar14[1] * fVar5);
                      fVar26 = (float)FUN_1402ad884((float)piVar14[2] * fVar5);
                      fVar27 = (float)FUN_1402ad884(((float)piVar14[3] * fVar5) / fVar35);
                      fVar28 = (float)FUN_1402ad884((float)piVar14[-8] * fVar5);
                      fVar29 = (float)FUN_1402ad884((float)piVar14[-7] * fVar5);
                      local_36c = (int)fVar29;
                      fVar29 = (float)FUN_1402ad884(((float)piVar14[-6] * fVar5) / fVar35);
                      local_368 = (int)fVar29;
                      if (piVar14 == piStack_2a0 + -9) {
                        fVar29 = (float)*(int *)(*local_388 + 0x38);
                      }
                      else {
                        fVar29 = (float)FUN_1402ad884((float)piVar14[10] * fVar5);
                      }
                      if (piVar14 == piStack_2a0 + -9) {
                        fVar30 = (float)(*(int *)(*local_388 + 0x3c) + *(int *)(*local_388 + 0x38));
                      }
                      else {
                        fVar30 = (float)FUN_1402ad884((float)piVar14[0xb] * fVar5);
                      }
                      if (piVar14 == piStack_2a0 + -9) {
                        fVar31 = (float)*(int *)(*local_388 + 0x40) / fVar35;
                      }
                      else {
                        fVar31 = (float)FUN_1402ad884(((float)piVar14[0xc] * fVar5) / fVar35);
                      }
                      if ((((((int)fVar25 == (int)fVar28) && ((int)fVar26 == local_36c)) &&
                           ((int)fVar27 == local_368)) &&
                          (((int)fVar25 == (int)fVar29 && ((int)fVar26 == (int)fVar30)))) &&
                         ((int)fVar27 == (int)fVar31)) {
                        FUN_1402d2760(piVar14,piVar14 + 9,
                                      (longlong)piStack_2a0 - (longlong)(piVar14 + 9));
                        piStack_2a0 = piStack_2a0 + -9;
                      }
                      else {
                        piVar14 = piVar14 + 9;
                      }
                    } while (piVar14 != piStack_2a0);
                  }
                  piVar14 = local_2a8 + (longlong)local_380 + 9;
                  if (piVar14 != piStack_2a0) {
                    do {
                      fVar25 = (float)FUN_1402ad884((float)piVar14[1] * fVar5);
                      fVar26 = (float)FUN_1402ad884((float)piVar14[2] * fVar5);
                      fVar27 = (float)FUN_1402ad884(((float)piVar14[3] * fVar5) / fVar35);
                      iVar17 = *piVar14;
                      fVar28 = (float)FUN_1402ad884((float)piVar14[-8] * fVar5);
                      fVar29 = (float)FUN_1402ad884((float)piVar14[-7] * fVar5);
                      fVar30 = (float)FUN_1402ad884(((float)piVar14[-6] * fVar5) / fVar35);
                      if ((((int)fVar25 == (int)fVar28) && ((int)fVar26 == (int)fVar29)) &&
                         (((int)fVar27 == (int)fVar30 && (iVar17 - piVar14[-9] < 0xf0)))) {
                        FUN_1402d2760(piVar14,piVar14 + 9,
                                      (longlong)piStack_2a0 - (longlong)(piVar14 + 9));
                        piStack_2a0 = piStack_2a0 + -9;
                      }
                      else {
                        piVar14 = piVar14 + 9;
                      }
                    } while (piVar14 != piStack_2a0);
                  }
                  if (lStack_190 != 0) {
                    uVar11 = lStack_180 - lStack_190 & 0xfffffffffffffff0;
                    lVar24 = lStack_190;
                    if (0xfff < uVar11) {
                      uVar11 = uVar11 + 0x27;
                      lVar24 = *(longlong *)(lStack_190 + -8);
                      if (0x1f < (lStack_190 - lVar24) - 8U) goto LAB_14004a42d;
                    }
                    FUN_140004c40(lVar24,uVar11);
                    lStack_190 = 0;
                    local_188 = 0;
                    lStack_180 = 0;
                  }
                  if (local_1b8 != 0) {
                    uVar11 = local_1a8 - local_1b8 & 0xfffffffffffffff0;
                    if (0xfff < uVar11) {
                      uVar11 = uVar11 + 0x27;
                      lVar24 = *(longlong *)(local_1b8 + -8);
                      if (0x1f < (local_1b8 - lVar24) - 8U) {
LAB_14004a42d:
                    /* WARNING: Subroutine does not return */
                        FUN_1402a2d34(lVar24,uVar11);
                      }
                    }
                    FUN_140004c40();
                    local_1b8 = 0;
                    uStack_1b0 = 0;
                    local_1a8 = 0;
                  }
                  if (lStack_150 != 0) {
                    uVar11 = lStack_140 - lStack_150 & 0xfffffffffffffff0;
                    lVar24 = lStack_150;
                    if (0xfff < uVar11) {
                      uVar11 = uVar11 + 0x27;
                      lVar24 = *(longlong *)(lStack_150 + -8);
                      if (0x1f < (lStack_150 - lVar24) - 8U) goto LAB_14004a433;
                    }
                    FUN_140004c40(lVar24,uVar11);
                    lStack_150 = 0;
                    local_148 = 0;
                    lStack_140 = 0;
                  }
                  if (local_178 != 0) {
                    uVar11 = local_168 - local_178 & 0xfffffffffffffff0;
                    if (0xfff < uVar11) {
                      uVar11 = uVar11 + 0x27;
                      lVar24 = *(longlong *)(local_178 + -8);
                      if (0x1f < (local_178 - lVar24) - 8U) {
LAB_14004a433:
                    /* WARNING: Subroutine does not return */
                        FUN_1402a2d34(lVar24,uVar11);
                      }
                    }
                    FUN_140004c40();
                    local_178 = 0;
                    uStack_170 = 0;
                    local_168 = 0;
                  }
                  if (lStack_100 != 0) {
                    uVar11 = lStack_f0 - lStack_100 & 0xfffffffffffffff0;
                    lVar24 = lStack_100;
                    if (0xfff < uVar11) {
                      uVar11 = uVar11 + 0x27;
                      lVar24 = *(longlong *)(lStack_100 + -8);
                      if (0x1f < (lStack_100 - lVar24) - 8U) goto LAB_14004a439;
                    }
                    FUN_140004c40(lVar24,uVar11);
                    lStack_100 = 0;
                    local_f8 = 0;
                    lStack_f0 = 0;
                  }
                  if (local_128 != 0) {
                    uVar11 = local_118 - local_128 & 0xfffffffffffffff0;
                    if (0xfff < uVar11) {
                      uVar11 = uVar11 + 0x27;
                      lVar24 = *(longlong *)(local_128 + -8);
                      if (0x1f < (local_128 - lVar24) - 8U) {
LAB_14004a439:
                    /* WARNING: Subroutine does not return */
                        FUN_1402a2d34(lVar24,uVar11);
                      }
                    }
                    FUN_140004c40();
                  }
                  uVar36 = (undefined4)DAT_140398618;
                  uVar37 = (undefined4)((ulonglong)DAT_140398618 >> 0x20);
                  fVar35 = DAT_1403985ec;
                  uVar23 = local_378;
                  dVar39 = DAT_140398678;
                }
                plVar10 = local_388;
                local_268 = 0;
                uStack_260 = 0;
                lVar24 = *local_388;
                local_278 = *(undefined4 *)(lVar24 + 0x4c);
                fStack_274 = (float)*(int *)(lVar24 + 0x38) * fVar35;
                fStack_270 = (float)(*(int *)(lVar24 + 0x3c) + *(int *)(lVar24 + 0x38)) * fVar35;
                fStack_26c = (float)*(int *)(lVar24 + 0x40) * fVar35;
                if ((*(int *)(lVar24 + 0x28) == 2) ||
                   (uStack_25c = uStack_25c & 0xffffff00, *(int *)(lVar24 + 0x28) - 5U < 2)) {
                  uStack_25c = CONCAT31(uStack_25c._1_3_,1);
                }
                local_258 = *(int *)(lVar24 + 0x50);
                if (piStack_2a0 == local_298) {
                  FUN_14004e850(&local_2a8,piStack_2a0,&local_278);
                }
                else {
                  *(ulonglong *)piStack_2a0 = CONCAT44(fStack_274,local_278);
                  *(ulonglong *)(piStack_2a0 + 2) = CONCAT44(fStack_26c,fStack_270);
                  auVar4._12_4_ = uStack_25c;
                  auVar4._0_12_ = ZEXT812(0);
                  *(undefined1 (*) [16])(piStack_2a0 + 4) = auVar4;
                  piStack_2a0[8] = local_258;
                  piStack_2a0 = piStack_2a0 + 9;
                }
                plVar19 = plStack_288;
                plVar13 = local_290;
                if (local_290 != plStack_288) {
                  do {
                    FUN_1400206a0(plVar13);
                    plVar13 = plVar13 + 2;
                  } while (plVar13 != plVar19);
                  plStack_288 = local_290;
                }
                plVar19 = local_348;
              }
              if (plStack_288 == local_280) {
                FUN_1400207a0(&local_290,plStack_288,plVar10);
              }
              else {
                *plStack_288 = 0;
                plStack_288[1] = 0;
                if (plVar10[1] != 0) {
                  LOCK();
                  piVar14 = (int *)(plVar10[1] + 8);
                  *piVar14 = *piVar14 + 1;
                  UNLOCK();
                }
                *plStack_288 = *plVar10;
                plStack_288[1] = plVar10[1];
                plStack_288 = plStack_288 + 2;
              }
              local_388 = plVar10 + 2;
              param_1 = local_328;
              uVar22 = local_374;
            } while (local_388 != plVar19);
          }
LAB_140049fe7:
          plVar19 = local_340;
        }
        else {
          if (iVar17 != 10) goto LAB_140049fe7;
          if (local_2a8 != piStack_2a0) {
            piStack_2a0 = local_2a8;
          }
          local_268 = 0;
          uStack_260 = 0;
          lVar24 = *local_340;
          local_278 = *(undefined4 *)(lVar24 + 0x4c);
          fStack_274 = (float)*(int *)(lVar24 + 0x38) * fVar35;
          fStack_270 = (float)(*(int *)(lVar24 + 0x3c) + *(int *)(lVar24 + 0x38)) * fVar35;
          fStack_26c = (float)*(int *)(lVar24 + 0x40) * fVar35;
          uStack_25c = (uint)uStack_25c._1_3_ << 8;
          local_258 = *(int *)(lVar24 + 0x50);
          if (piStack_2a0 == local_298) {
            FUN_14004e850(&local_2a8,piStack_2a0,&local_278);
          }
          else {
            *(ulonglong *)piStack_2a0 = CONCAT44(fStack_274,local_278);
            *(ulonglong *)(piStack_2a0 + 2) = CONCAT44(fStack_26c,fStack_270);
            piStack_2a0[4] = 0;
            piStack_2a0[5] = 0;
            *(ulonglong *)(piStack_2a0 + 6) = (ulonglong)uVar7 << 0x28;
            piStack_2a0[8] = local_258;
            piStack_2a0 = piStack_2a0 + 9;
          }
          plVar10 = plStack_288;
          plVar13 = local_290;
          if (local_290 != plStack_288) {
            do {
              FUN_1400206a0(plVar13);
              plVar13 = plVar13 + 2;
            } while (plVar13 != plVar10);
            plStack_288 = local_290;
          }
          if (plStack_288 == local_280) {
            FUN_1400207a0(&local_290,plStack_288,plVar19);
          }
          else {
            *plStack_288 = 0;
            plStack_288[1] = 0;
            if (plVar19[1] != 0) {
              LOCK();
              piVar14 = (int *)(plVar19[1] + 8);
              *piVar14 = *piVar14 + 1;
              UNLOCK();
            }
            *plStack_288 = *plVar19;
            plStack_288[1] = plVar19[1];
            plStack_288 = plStack_288 + 2;
          }
          plVar10 = *(longlong **)(*plVar19 + 0x60);
          for (plVar13 = *(longlong **)(*plVar19 + 0x58); plVar13 != plVar10; plVar13 = plVar13 + 2)
          {
            local_268 = 0;
            uStack_260 = 0;
            lVar24 = *plVar13;
            local_278 = *(undefined4 *)(lVar24 + 0x4c);
            fStack_274 = (float)*(int *)(lVar24 + 0x38) * fVar35;
            fStack_270 = (float)(*(int *)(lVar24 + 0x3c) + *(int *)(lVar24 + 0x38)) * fVar35;
            fStack_26c = (float)*(int *)(lVar24 + 0x40) * fVar35;
            uStack_25c = uStack_25c & 0xffffff00;
            local_258 = *(int *)(lVar24 + 0x50);
            if (piStack_2a0 == local_298) {
              FUN_14004e850(&local_2a8,piStack_2a0,&local_278);
            }
            else {
              *(ulonglong *)piStack_2a0 = CONCAT44(fStack_274,local_278);
              *(ulonglong *)(piStack_2a0 + 2) = CONCAT44(fStack_26c,fStack_270);
              piStack_2a0[4] = 0;
              piStack_2a0[5] = 0;
              *(ulonglong *)(piStack_2a0 + 6) = (ulonglong)uStack_25c << 0x20;
              piStack_2a0[8] = local_258;
              piStack_2a0 = piStack_2a0 + 9;
            }
          }
        }
        piVar14 = piStack_2a0;
        if (local_208 != plStack_200) {
          plStack_200 = local_208;
        }
        piVar15 = local_2a8;
        if (local_2a8 != piStack_2a0) {
          do {
            if ((char)piVar15[7] == '\0') {
              local_380 = piVar15;
              if (plStack_200 == local_1f8) {
                FUN_140009e00(&local_208,plStack_200,&local_380);
                goto LAB_14004a097;
              }
              *plStack_200 = (longlong)piVar15;
              plStack_200 = plStack_200 + 1;
            }
            else {
              plVar10 = local_208;
              if (local_208 != plStack_200) {
                do {
                  lVar24 = *plVar10;
                  *(int *)(lVar24 + 0x10) = *piVar15;
                  *(int *)(lVar24 + 0x14) = piVar15[1];
                  *(int *)(lVar24 + 0x18) = piVar15[2];
                  plVar10 = plVar10 + 1;
                } while (plVar10 != plStack_200);
                if (local_208 != plStack_200) {
                  plStack_200 = local_208;
                }
              }
              piVar15[4] = *piVar15;
LAB_14004a097:
            }
            piVar15 = piVar15 + 9;
          } while (piVar15 != piVar14);
        }
        if (*(longlong *)(*plVar19 + 0x80) == 0) {
          puVar9 = (undefined8 *)FUN_1400f3188(0x28);
          if (puVar9 == (undefined8 *)0x0) {
            puVar9 = (undefined8 *)0x0;
          }
          else {
            *puVar9 = 0;
            puVar9[1] = 0;
            puVar9[2] = 0;
            puVar9[3] = 0;
            puVar9[4] = 0;
          }
          uVar22 = uVar22 | 1;
          lVar24 = *(longlong *)(*plVar19 + 0x80);
          *(undefined8 **)(*plVar19 + 0x80) = puVar9;
          local_374 = uVar22;
          if (lVar24 != 0) {
            FUN_14004ce60(lVar24 + 0x10);
            plVar10 = *(longlong **)(lVar24 + 8);
            if (plVar10 != (longlong *)0x0) {
              LOCK();
              piVar14 = (int *)((longlong)plVar10 + 0xc);
              iVar17 = *piVar14;
              *piVar14 = *piVar14 + -1;
              UNLOCK();
              if (iVar17 == 1) {
                (**(code **)(*plVar10 + 8))();
              }
            }
            FUN_140004c40(lVar24,0x28);
          }
        }
        lVar24 = *plVar19;
        plVar10 = *(longlong **)(lVar24 + 0x80);
        lVar1 = plVar19[1];
        lVar20 = 0;
        lVar21 = 0;
        if (lVar1 != 0) {
          LOCK();
          *(int *)(lVar1 + 0xc) = *(int *)(lVar1 + 0xc) + 1;
          UNLOCK();
          lVar20 = lVar24;
          lVar21 = lVar1;
        }
        *plVar10 = lVar20;
        plVar13 = (longlong *)plVar10[1];
        plVar10[1] = lVar21;
        if (plVar13 != (longlong *)0x0) {
          LOCK();
          piVar14 = (int *)((longlong)plVar13 + 0xc);
          iVar17 = *piVar14;
          *piVar14 = *piVar14 + -1;
          UNLOCK();
          if (iVar17 == 1) {
            (**(code **)(*plVar13 + 8))();
          }
        }
        lVar24 = *(longlong *)(*plVar19 + 0x80);
        ppiVar16 = (int **)(lVar24 + 0x10);
        if (ppiVar16 != &local_2a8) {
          piVar14 = *ppiVar16;
          if (piVar14 != (int *)0x0) {
            uVar11 = ((*(longlong *)(lVar24 + 0x20) - (longlong)piVar14) / 0x24) * 0x24;
            piVar15 = piVar14;
            if (0xfff < uVar11) {
              piVar15 = *(int **)(piVar14 + -2);
              if (0x1f < (ulonglong)((longlong)piVar14 + (-8 - (longlong)piVar15))) {
                    /* WARNING: Subroutine does not return */
                FUN_1402a2d34(piVar15,uVar11 + 0x27);
              }
            }
            FUN_140004c40(piVar15);
            *ppiVar16 = (int *)0x0;
            *(undefined8 *)(lVar24 + 0x18) = 0;
            *(undefined8 *)(lVar24 + 0x20) = 0;
          }
          *ppiVar16 = local_2a8;
          *(int **)(lVar24 + 0x18) = piStack_2a0;
          *(int **)(lVar24 + 0x20) = local_298;
          local_2a8 = (int *)0x0;
          piStack_2a0 = (int *)0x0;
          local_298 = (int *)0x0;
        }
        lVar24 = *plVar19;
      }
      if (*(longlong *)(lVar24 + 0x60) - *(longlong *)(lVar24 + 0x58) >> 4 != 0) {
        FUN_140048f50(param_1);
      }
      local_340 = plVar19 + 2;
    } while (local_340 != local_320);
  }
  if (local_250 != (double *)0x0) {
    uVar11 = (longlong)local_240 - (longlong)local_250 & 0xfffffffffffffff0;
    if (0xfff < uVar11) {
      if (0x1f < (ulonglong)((longlong)local_250 + (-8 - (longlong)local_250[-1]))) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(local_250[-1],uVar11 + 0x27);
      }
    }
    FUN_140004c40();
    local_250 = (double *)0x0;
    pdStack_248 = (double *)0x0;
    local_240 = (double *)0x0;
  }
  if (local_238 != (double *)0x0) {
    uVar11 = (longlong)local_228 - (longlong)local_238 & 0xfffffffffffffff0;
    if (0xfff < uVar11) {
      if (0x1f < (ulonglong)((longlong)local_238 + (-8 - (longlong)local_238[-1]))) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(local_238[-1],uVar11 + 0x27);
      }
    }
    FUN_140004c40();
    local_238 = (double *)0x0;
    pdStack_230 = (double *)0x0;
    local_228 = (double *)0x0;
  }
  if (local_220 != (double *)0x0) {
    uVar11 = (longlong)local_210 - (longlong)local_220 & 0xfffffffffffffff0;
    if (0xfff < uVar11) {
      if (0x1f < (ulonglong)((longlong)local_220 + (-8 - (longlong)local_220[-1]))) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(local_220[-1],uVar11 + 0x27);
      }
    }
    FUN_140004c40();
    local_220 = (double *)0x0;
    pdStack_218 = (double *)0x0;
    local_210 = (double *)0x0;
  }
  if (local_208 != (longlong *)0x0) {
    uVar11 = ((longlong)local_1f8 - (longlong)local_208 >> 3) * 8;
    if (0xfff < uVar11) {
      if (0x1f < (ulonglong)((longlong)local_208 + (-8 - local_208[-1]))) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(local_208[-1],uVar11 + 0x27);
      }
    }
    FUN_140004c40();
    local_208 = (longlong *)0x0;
    plStack_200 = (longlong *)0x0;
    local_1f8 = (longlong *)0x0;
  }
  FUN_14004ce60(&local_2a8);
  FUN_1400201d0(&local_290);
  return;
}


