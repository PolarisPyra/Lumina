=== FUN_1400239e0 1400239e0

undefined8 FUN_1400239e0(longlong param_1,undefined8 param_2)

{
  FUN_140050f20(*(undefined8 *)(param_1 + 8));
  return param_2;
}


=== FUN_140023a00 140023a00

undefined8 FUN_140023a00(longlong param_1,undefined8 param_2)

{
  FUN_140054fb0(*(undefined8 *)(param_1 + 8));
  return param_2;
}


=== FUN_140023a20 140023a20

undefined8 * FUN_140023a20(longlong param_1,undefined8 *param_2)

{
  int *piVar1;
  longlong lVar2;
  
  lVar2 = *(longlong *)(param_1 + 8);
  *param_2 = 0;
  param_2[1] = 0;
  if (*(longlong *)(lVar2 + 0x40) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(lVar2 + 0x40) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  *param_2 = *(undefined8 *)(lVar2 + 0x38);
  param_2[1] = *(undefined8 *)(lVar2 + 0x40);
  return param_2;
}


=== FUN_140051b20 140051b20

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140051b20(undefined8 param_1,longlong param_2,undefined8 param_3,int param_4)

{
  undefined8 *puVar1;
  uint uVar2;
  undefined4 uVar3;
  undefined4 uVar4;
  ushort uVar5;
  int iVar6;
  undefined8 uVar7;
  undefined8 *puVar8;
  undefined1 auStack_c8 [32];
  undefined4 local_a8;
  undefined4 local_a0;
  undefined4 local_98;
  float local_90;
  undefined4 local_88;
  undefined4 local_80;
  undefined4 local_78;
  undefined8 local_70;
  undefined8 local_68;
  undefined8 local_60;
  undefined8 local_58;
  ulonglong local_50;
  
  local_50 = DAT_1403f19c0 ^ (ulonglong)auStack_c8;
  param_4 = param_4 + 1;
  puVar8 = &local_58;
  if (param_4 < 1) {
    param_4 = 0;
  }
  FUN_140004260(&local_58,4,L"%03d",param_4);
  lstrlenW((LPCWSTR)&local_58);
  uVar4 = DAT_140398780;
  uVar3 = DAT_140398758;
  uVar5 = (ushort)local_58;
  do {
    if (uVar5 == 0) {
      return;
    }
    uVar2 = (uint)local_58 & 0xffff;
    switch(uVar2) {
    case 0x2e:
      iVar6 = 0x37;
      break;
    case 0x2f:
      iVar6 = 0x32;
      break;
    case 0x30:
    case 0x31:
    case 0x32:
    case 0x33:
    case 0x34:
    case 0x35:
    case 0x36:
    case 0x37:
    case 0x38:
    case 0x39:
      iVar6 = (uVar2 - 0x30) * 5;
      break;
    default:
      goto switchD_140051bec_default;
    }
    puVar1 = *(undefined8 **)(param_2 + 8);
    if (*(longlong *)(param_2 + 0x38) == 0) {
      uVar7 = 0;
    }
    else {
      uVar7 = *(undefined8 *)(*(longlong *)(param_2 + 0x38) + 8);
    }
    local_60 = 0;
    local_68 = 0;
    local_70 = 0;
    local_78 = 2;
    local_80 = uVar3;
    local_88 = uVar3;
    local_90 = (float)iVar6;
    local_98 = uVar4;
    local_a0 = uVar3;
    local_a8 = uVar3;
    iVar6 = GdipDrawImageRectRect(*puVar1,uVar7);
    if (iVar6 != 0) {
      *(int *)(puVar1 + 1) = iVar6;
    }
switchD_140051bec_default:
    uVar5 = *(ushort *)((longlong)puVar8 + 2);
    puVar8 = (undefined8 *)((longlong)puVar8 + 2);
    local_58 = (ulonglong)uVar5;
  } while( true );
}


=== FUN_140051d00 140051d00

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140051d00(longlong *param_1,longlong param_2)

{
  int *piVar1;
  undefined8 *puVar2;
  double dVar3;
  int iVar4;
  longlong *plVar5;
  longlong lVar6;
  longlong lVar7;
  longlong *plVar8;
  longlong *plVar9;
  longlong *plVar10;
  int iVar11;
  longlong *plVar12;
  double dVar13;
  undefined1 auStack_b8 [32];
  float local_98;
  int local_90;
  longlong *local_88;
  longlong *local_80;
  undefined8 local_78;
  longlong *plStack_70;
  longlong local_68;
  longlong *plStack_60;
  ulonglong local_58;
  
  local_58 = DAT_1403f19c0 ^ (ulonglong)auStack_b8;
  puVar2 = *(undefined8 **)(param_2 + 8);
  iVar4 = GdipSetInterpolationMode(*puVar2,5);
  if (iVar4 != 0) {
    *(int *)(puVar2 + 1) = iVar4;
  }
  puVar2 = *(undefined8 **)(param_2 + 8);
  iVar4 = GdipSetSmoothingMode(*puVar2,4);
  if (iVar4 != 0) {
    *(int *)(puVar2 + 1) = iVar4;
  }
  plVar9 = *(longlong **)(param_1[5] + 0x330);
  for (plVar5 = *(longlong **)(param_1[5] + 0x328); plVar5 != plVar9; plVar5 = plVar5 + 2) {
    lVar6 = *plVar5;
    if (((*(int *)(lVar6 + 0x24) - 5U < 2) &&
        (*(int *)(param_2 + 0x2c) <=
         *(int *)(*(longlong *)(*(longlong *)(lVar6 + 0x60) + -0x10) + 0x4c))) &&
       (*(int *)(lVar6 + 0x4c) <= *(int *)(param_2 + 0x30))) {
      (**(code **)(*param_1 + 0x40))(param_1,param_2,plVar5);
    }
  }
  puVar2 = *(undefined8 **)(param_2 + 8);
  iVar4 = GdipSetSmoothingMode(*puVar2,3);
  if (iVar4 != 0) {
    *(int *)(puVar2 + 1) = iVar4;
  }
  (**(code **)(*param_1 + 0x18))(param_1,param_2,param_1[5] + 0x328);
  puVar2 = *(undefined8 **)(param_2 + 8);
  iVar4 = GdipSetSmoothingMode(*puVar2,4);
  if (iVar4 != 0) {
    *(int *)(puVar2 + 1) = iVar4;
  }
  (**(code **)(*param_1 + 0x20))(param_1,param_2,param_1[5] + 0x328);
  (**(code **)(*param_1 + 0x28))(param_1,param_2);
  puVar2 = *(undefined8 **)(param_2 + 8);
  iVar4 = GdipSetSmoothingMode(*puVar2,3);
  if (iVar4 != 0) {
    *(int *)(puVar2 + 1) = iVar4;
  }
  (**(code **)(*param_1 + 0x10))(param_1,param_2,param_1[5] + 0x328);
  iVar4 = 0x10;
  iVar11 = 0x10;
  do {
    plVar9 = *(longlong **)(param_1[5] + 0x330);
    for (plVar5 = *(longlong **)(param_1[5] + 0x328); plVar5 != plVar9; plVar5 = plVar5 + 2) {
      lVar6 = *plVar5;
      if (((*(int *)(lVar6 + 0x3c) == iVar11) && (*(int *)(lVar6 + 0x24) - 5U < 2)) &&
         ((*(int *)(lVar6 + 0x28) == 1 &&
          ((plVar10 = *(longlong **)(lVar6 + 0x60),
           *(int *)(param_2 + 0x2c) <= *(int *)(plVar10[-2] + 0x4c) &&
           (*(int *)(lVar6 + 0x4c) <= *(int *)(param_2 + 0x30))))))) {
        for (plVar12 = *(longlong **)(lVar6 + 0x58); plVar12 != plVar10; plVar12 = plVar12 + 2) {
          lVar6 = *plVar12;
          if (((*(int *)(param_2 + 0x2c) <= *(int *)(lVar6 + 0x4c)) &&
              (*(int *)(lVar6 + 0x4c) <= *(int *)(param_2 + 0x30))) &&
             ((*(int *)(lVar6 + 0x28) == 2 || (*(int *)(lVar6 + 0x28) == 5)))) {
            for (plVar8 = *(longlong **)(lVar6 + 0x58);
                (plVar8 != *(longlong **)(lVar6 + 0x60) && (*(int *)(*plVar8 + 0x24) != 7));
                plVar8 = plVar8 + 2) {
            }
            local_90 = 0;
            local_98 = 0.0;
            if (plVar8 == *(longlong **)(lVar6 + 0x60)) {
              plVar8 = plVar12;
            }
            else {
              plVar8 = *(longlong **)(lVar6 + 0x58);
            }
            (**(code **)(*param_1 + 0x38))(param_1,param_2,plVar8);
          }
        }
        local_90 = 0;
        local_98 = 0.0;
        (**(code **)(*param_1 + 0x38))(param_1,param_2,plVar5);
      }
    }
    iVar11 = iVar11 + -1;
  } while (0 < iVar11);
  do {
    plVar9 = *(longlong **)(param_1[5] + 0x330);
    for (plVar5 = *(longlong **)(param_1[5] + 0x328); plVar5 != plVar9; plVar5 = plVar5 + 2) {
      lVar6 = *plVar5;
      if ((((*(int *)(lVar6 + 0x3c) == iVar4) && (*(int *)(lVar6 + 0x24) - 1U < 4)) &&
          (*(int *)(param_2 + 0x2c) <= *(int *)(lVar6 + 0x4c))) &&
         (*(int *)(lVar6 + 0x4c) <= *(int *)(param_2 + 0x30))) {
        local_90 = 0;
        local_98 = 0.0;
        (**(code **)(*param_1 + 0x38))(param_1,param_2,plVar5);
      }
    }
    iVar4 = iVar4 + -1;
  } while (0 < iVar4);
  (**(code **)(*param_1 + 0x30))(param_1,param_2,param_1[5] + 0x328);
  dVar3 = DAT_140398678;
  plVar9 = *(longlong **)(param_1[5] + 0x328);
  plVar5 = *(longlong **)(param_1[5] + 0x330);
  if (plVar9 != plVar5) {
    local_88 = plVar5;
    do {
      lVar6 = *plVar9;
      if ((*(int *)(lVar6 + 0x24) == 10) && (*(int *)(lVar6 + 0x28) == 1)) {
        lVar7 = *(longlong *)(lVar6 + 0x60);
        if ((*(int *)(param_2 + 0x2c) <= *(int *)(*(longlong *)(lVar7 + -0x10) + 0x4c)) &&
           ((*(int *)(lVar6 + 0x4c) <= *(int *)(param_2 + 0x30) && (*(int *)(lVar6 + 0x44) != 0))))
        {
          if (*(longlong *)(lVar7 + -8) != 0) {
            LOCK();
            piVar1 = (int *)(*(longlong *)(lVar7 + -8) + 8);
            *piVar1 = *piVar1 + 1;
            UNLOCK();
          }
          local_78 = *(undefined8 *)(lVar7 + -0x10);
          plStack_70 = *(longlong **)(lVar7 + -8);
          if (plVar9[1] != 0) {
            LOCK();
            piVar1 = (int *)(plVar9[1] + 8);
            *piVar1 = *piVar1 + 1;
            UNLOCK();
          }
          lVar7 = *plVar9;
          plVar5 = (longlong *)plVar9[1];
          local_90 = *(int *)(lVar7 + 0x4c);
          iVar4 = *(int *)(lVar7 + 0x44) + local_90;
          local_98 = (float)(*(int *)(lVar7 + 0x3c) + *(int *)(lVar7 + 0x38));
          local_68 = lVar7;
          plStack_60 = plVar5;
          (**(code **)(*param_1 + 0x38))(param_1,param_2,plVar9);
          lVar6 = *plVar9;
          if (*(int *)(lVar6 + 0x44) < 0x7fffffff) {
            local_80 = *(longlong **)(lVar6 + 0x60);
            plVar10 = *(longlong **)(lVar6 + 0x58);
            plVar12 = plVar5;
            if (plVar10 != local_80) {
              do {
                lVar6 = *plVar10;
                if (iVar4 <= *(int *)(lVar6 + 0x4c)) {
                  do {
                    dVar13 = (double)(((float)iVar4 - (float)*(int *)(lVar7 + 0x4c)) /
                                     ((float)*(int *)(lVar6 + 0x4c) - (float)*(int *)(lVar7 + 0x4c))
                                     );
                    local_98 = (float)((double)(*(int *)(lVar6 + 0x3c) + *(int *)(lVar6 + 0x38)) *
                                       dVar13 + (double)(*(int *)(lVar7 + 0x3c) +
                                                        *(int *)(lVar7 + 0x38)) * (dVar3 - dVar13));
                    local_90 = iVar4;
                    (**(code **)(*param_1 + 0x38))(param_1,param_2,&local_78);
                    iVar4 = iVar4 + *(int *)(*plVar9 + 0x44);
                    lVar6 = *plVar10;
                  } while (iVar4 <= *(int *)(lVar6 + 0x4c));
                }
                if (plVar10[1] != 0) {
                  LOCK();
                  piVar1 = (int *)(plVar10[1] + 8);
                  *piVar1 = *piVar1 + 1;
                  UNLOCK();
                }
                lVar7 = *plVar10;
                plVar5 = (longlong *)plVar10[1];
                local_68 = lVar7;
                plStack_60 = plVar5;
                if (plVar12 != (longlong *)0x0) {
                  LOCK();
                  plVar8 = plVar12 + 1;
                  lVar6 = *plVar8;
                  *(int *)plVar8 = (int)*plVar8 + -1;
                  UNLOCK();
                  if ((int)lVar6 == 1) {
                    (**(code **)*plVar12)(plVar12);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar12 + 0xc);
                    iVar11 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    if (iVar11 == 1) {
                      (**(code **)(*plVar12 + 8))(plVar12);
                    }
                  }
                }
                plVar10 = plVar10 + 2;
                plVar12 = plVar5;
              } while (plVar10 != local_80);
            }
          }
          if (plVar5 != (longlong *)0x0) {
            LOCK();
            plVar10 = plVar5 + 1;
            lVar6 = *plVar10;
            *(int *)plVar10 = (int)*plVar10 + -1;
            UNLOCK();
            if ((int)lVar6 == 1) {
              (**(code **)*plVar5)(plVar5);
              LOCK();
              piVar1 = (int *)((longlong)plVar5 + 0xc);
              iVar4 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar4 == 1) {
                (**(code **)(*plVar5 + 8))(plVar5);
              }
            }
          }
          plVar5 = plStack_70;
          if (plStack_70 != (longlong *)0x0) {
            LOCK();
            plVar10 = plStack_70 + 1;
            lVar6 = *plVar10;
            *(int *)plVar10 = (int)*plVar10 + -1;
            UNLOCK();
            if ((int)lVar6 == 1) {
              (**(code **)*plStack_70)(plStack_70);
              LOCK();
              piVar1 = (int *)((longlong)plVar5 + 0xc);
              iVar4 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar4 == 1) {
                (**(code **)(*plVar5 + 8))(plVar5);
              }
            }
          }
        }
        plVar5 = local_88;
      }
      plVar9 = plVar9 + 2;
    } while (plVar9 != plVar5);
  }
  return;
}


=== FUN_140052330 140052330

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_140052330(longlong *param_1,longlong param_2,longlong *param_3)

{
  longlong lVar1;
  undefined8 *puVar2;
  float fVar3;
  float fVar4;
  float fVar5;
  int iVar6;
  undefined4 uVar7;
  int iVar8;
  undefined8 uVar9;
  bool bVar10;
  ulonglong uVar11;
  longlong *plVar12;
  int iVar13;
  int iVar14;
  int iVar15;
  int iVar16;
  longlong *plVar17;
  int iVar18;
  float fVar19;
  float fVar20;
  double dVar21;
  double dVar22;
  float fVar23;
  float fVar24;
  float fVar25;
  float fVar26;
  float fVar27;
  undefined1 auStack_218 [32];
  undefined4 local_1f8;
  longlong *local_1e8;
  float local_1e0;
  float local_1dc;
  float local_1d8;
  float local_1d4;
  float local_1d0;
  float local_1cc;
  float local_1c8;
  float local_1c4;
  float local_1c0;
  float local_1bc;
  float local_1b8;
  float local_1b4;
  float local_1b0;
  float local_1ac;
  float local_1a8;
  float local_1a4;
  float local_1a0;
  float local_19c;
  float local_198;
  float local_194;
  float local_190;
  float local_18c;
  float local_188;
  float local_184;
  float local_180;
  float local_17c;
  float local_178;
  float local_174;
  float local_170;
  float local_16c;
  float local_168;
  float local_164;
  float local_160;
  float local_15c;
  float local_158;
  float local_154;
  float local_150;
  float local_14c;
  float local_148;
  float local_144;
  float local_140;
  float local_13c;
  float local_138;
  float local_134;
  float local_130;
  float local_12c;
  float local_128;
  float local_124;
  longlong *local_120;
  undefined8 local_118;
  longlong local_110;
  float *pfStack_108;
  float *local_100;
  undefined8 local_f8;
  undefined8 local_f0;
  ulonglong local_e8;
  
  fVar5 = DAT_140398780;
  fVar4 = DAT_140398768;
  fVar3 = DAT_140398728;
  local_e8 = DAT_1403f19c0 ^ (ulonglong)auStack_218;
  plVar12 = (longlong *)*param_3;
  plVar17 = (longlong *)param_3[1];
  if (plVar12 == plVar17) {
    return;
  }
  fVar24 = DAT_14039876c;
  fVar23 = DAT_1403987a8;
  fVar27 = DAT_14039878c;
  dVar22 = DAT_140398678;
  fVar19 = DAT_1403985ec;
  fVar20 = DAT_140398640;
  local_1e8 = plVar17;
  local_120 = param_1;
  do {
    lVar1 = *plVar12;
    if (((*(int *)(lVar1 + 0x24) == 7) &&
        (iVar8 = *(int *)(lVar1 + 0x4c), *(int *)(param_2 + 0x2c) <= iVar8)) &&
       (iVar8 <= *(int *)(param_2 + 0x30))) {
      dVar21 = (double)(((float)iVar8 - (float)*(int *)(param_2 + 0x20)) /
                       ((float)*(int *)(param_2 + 0x24) - (float)*(int *)(param_2 + 0x20)));
      dVar21 = (double)FUN_1402a8ee4((dVar22 - dVar21) * (double)*(int *)(param_2 + 0x18) +
                                     (double)*(int *)(param_2 + 0x1c) * dVar21);
      iVar15 = (int)dVar21;
      lVar1 = *plVar12;
      iVar8 = *(int *)(lVar1 + 0x3c);
      dVar21 = (double)(((float)*(int *)(lVar1 + 0x38) + (float)iVar8 * DAT_14039860c) * fVar19);
      iVar18 = (int)((dVar22 - dVar21) * (double)*(int *)(param_2 + 0x10) +
                    (double)*(int *)(param_2 + 0x14) * dVar21);
      iVar14 = iVar8;
      if (iVar8 < 1) {
        iVar14 = 0;
      }
      iVar6 = 0x10;
      if (iVar14 < 0x10) {
        iVar6 = iVar14;
      }
      iVar14 = (int)((float)((*(int *)(param_2 + 0x14) - *(int *)(param_2 + 0x10)) * iVar8) * fVar19
                    * (float)(&DAT_140348df0)[iVar6]);
      if ((iVar8 == 1) && ((*(int *)(lVar1 + 0x2c) - 2U < 2 || (*(int *)(lVar1 + 0x2c) - 7U < 4))))
      {
        iVar14 = iVar14 + 3;
        iVar15 = iVar15 + -3;
      }
      iVar13 = iVar18 - iVar14 / 2;
      iVar8 = iVar14 / 2 + iVar18;
      local_110 = 0;
      pfStack_108 = (float *)0x0;
      local_100 = (float *)0x0;
      iVar6 = *(int *)(lVar1 + 0x2c);
      switch(iVar6) {
      case 2:
        fVar27 = (float)iVar13;
        fVar20 = (float)iVar15;
        fVar19 = fVar20 - fVar3;
        local_1e0 = fVar27;
        local_1dc = fVar19;
        FUN_14003c970(&local_110,0,&local_1e0);
        fVar24 = fVar20 - fVar5;
        local_1d8 = fVar27;
        local_1d4 = fVar24;
        if (pfStack_108 == local_100) {
          FUN_14003c970(&local_110,pfStack_108,&local_1d8);
        }
        else {
          *pfStack_108 = fVar27;
          pfStack_108[1] = fVar24;
          pfStack_108 = pfStack_108 + 2;
        }
        fVar27 = (float)iVar18;
        local_1cc = fVar20 - DAT_14039878c;
        local_1d0 = fVar27;
        if (pfStack_108 == local_100) {
          FUN_14003c970(&local_110,pfStack_108,&local_1d0);
        }
        else {
          *pfStack_108 = fVar27;
          pfStack_108[1] = local_1cc;
          pfStack_108 = pfStack_108 + 2;
        }
        fVar25 = (float)iVar8;
        local_1c8 = fVar25;
        local_1c4 = fVar24;
        if (pfStack_108 == local_100) {
          FUN_14003c970(&local_110,pfStack_108,&local_1c8);
        }
        else {
          *pfStack_108 = fVar25;
          pfStack_108[1] = fVar24;
          pfStack_108 = pfStack_108 + 2;
        }
        local_1c0 = fVar25;
        local_1bc = fVar19;
        if (pfStack_108 == local_100) {
          FUN_14003c970(&local_110,pfStack_108,&local_1c0);
        }
        else {
          *pfStack_108 = fVar25;
          pfStack_108[1] = fVar19;
          pfStack_108 = pfStack_108 + 2;
        }
        fVar20 = fVar20 - fVar4;
        local_1b8 = fVar27;
        local_1b4 = fVar20;
        if (pfStack_108 == local_100) {
          FUN_14003c970(&local_110,pfStack_108,&local_1b8);
        }
        else {
LAB_140052708:
          *pfStack_108 = (float)iVar18;
          pfStack_108[1] = fVar20;
          pfStack_108 = pfStack_108 + 2;
        }
        break;
      case 3:
        fVar19 = (float)iVar13;
        fVar20 = (float)iVar15;
        fVar27 = fVar20 - fVar27;
        local_1b0 = fVar19;
        local_1ac = fVar27;
        FUN_14003c970(&local_110,0,&local_1b0);
        fVar24 = fVar20 - fVar4;
        local_1a8 = fVar19;
        local_1a4 = fVar24;
        if (pfStack_108 == local_100) {
          FUN_14003c970(&local_110,pfStack_108,&local_1a8);
        }
        else {
          *pfStack_108 = fVar19;
          pfStack_108[1] = fVar24;
          pfStack_108 = pfStack_108 + 2;
        }
        fVar19 = (float)iVar18;
        local_19c = fVar20 - fVar3;
        local_1a0 = fVar19;
        if (pfStack_108 == local_100) {
          FUN_14003c970(&local_110,pfStack_108,&local_1a0);
        }
        else {
          *pfStack_108 = fVar19;
          pfStack_108[1] = local_19c;
          pfStack_108 = pfStack_108 + 2;
        }
        fVar25 = (float)iVar8;
        local_198 = fVar25;
        local_194 = fVar24;
        if (pfStack_108 == local_100) {
          FUN_14003c970(&local_110,pfStack_108,&local_198);
        }
        else {
          *pfStack_108 = fVar25;
          pfStack_108[1] = fVar24;
          pfStack_108 = pfStack_108 + 2;
        }
        local_190 = fVar25;
        local_18c = fVar27;
        if (pfStack_108 == local_100) {
          FUN_14003c970(&local_110,pfStack_108,&local_190);
        }
        else {
          *pfStack_108 = fVar25;
          pfStack_108[1] = fVar27;
          pfStack_108 = pfStack_108 + 2;
        }
        fVar20 = fVar20 - fVar5;
        local_188 = fVar19;
        local_184 = fVar20;
        if (pfStack_108 != local_100) goto LAB_140052708;
        FUN_14003c970(&local_110,pfStack_108,&local_188);
        break;
      default:
        goto switchD_140052597_caseD_4;
      case 7:
      case 8:
        iVar16 = 1;
        if (iVar6 == 7) {
          iVar16 = -1;
        }
        fVar20 = (float)*(int *)(lVar1 + 0x3c) * fVar20;
        fVar24 = (float)((int)(iVar14 + (iVar14 >> 0x1f & 7U)) >> 3);
        if (fVar24 <= fVar20) {
          fVar20 = fVar24;
        }
        fVar23 = (float)(iVar16 * 9) / fVar23;
        fVar19 = (float)iVar15;
        fVar26 = fVar19 - fVar3;
        local_180 = (float)iVar13;
        local_17c = fVar26;
        FUN_14003c970(&local_110,0,&local_180);
        fVar25 = fVar23 * _DAT_140398790;
        local_178 = fVar25 + (float)iVar13;
        fVar24 = fVar19 - fVar5;
        local_174 = fVar24;
        if (pfStack_108 == local_100) {
          FUN_14003c970(&local_110,pfStack_108,&local_178);
        }
        else {
          *pfStack_108 = local_178;
          pfStack_108[1] = fVar24;
          pfStack_108 = pfStack_108 + 2;
        }
        local_170 = (float)(iVar16 * 9 + (int)((float)iVar16 * fVar20) + iVar18);
        local_16c = fVar19 - fVar27;
        if (pfStack_108 == local_100) {
          FUN_14003c970(&local_110,pfStack_108,&local_170);
        }
        else {
          *pfStack_108 = local_170;
          pfStack_108[1] = local_16c;
          pfStack_108 = pfStack_108 + 2;
        }
        fVar27 = (float)iVar8;
        local_168 = fVar25 + fVar27;
        local_164 = fVar24;
        if (pfStack_108 == local_100) {
          FUN_14003c970(&local_110,pfStack_108,&local_168);
        }
        else {
          *pfStack_108 = local_168;
          pfStack_108[1] = fVar24;
          pfStack_108 = pfStack_108 + 2;
        }
        local_160 = fVar27;
        local_15c = fVar26;
        if (pfStack_108 == local_100) {
          FUN_14003c970(&local_110,pfStack_108,&local_160);
        }
        else {
          *pfStack_108 = fVar27;
          pfStack_108[1] = fVar26;
          pfStack_108 = pfStack_108 + 2;
        }
        fVar24 = DAT_14039876c;
        local_158 = fVar23 * DAT_14039876c + (float)(iVar18 + (int)((float)iVar16 * fVar20));
        local_154 = fVar19 - fVar4;
        if (pfStack_108 == local_100) {
          FUN_14003c970(&local_110,pfStack_108,&local_158);
          plVar17 = local_1e8;
          fVar23 = DAT_1403987a8;
        }
        else {
          *pfStack_108 = local_158;
          pfStack_108[1] = local_154;
          pfStack_108 = pfStack_108 + 2;
          plVar17 = local_1e8;
          fVar23 = DAT_1403987a8;
        }
        goto LAB_140052d18;
      case 9:
      case 10:
        iVar16 = 9;
        if (iVar6 == 10) {
          iVar16 = -9;
        }
        fVar20 = (float)*(int *)(lVar1 + 0x3c) * fVar20;
        fVar19 = (float)((int)(iVar14 + (iVar14 >> 0x1f & 7U)) >> 3);
        if (fVar19 <= fVar20) {
          fVar20 = fVar19;
        }
        iVar14 = -1;
        if (iVar6 == 10) {
          iVar14 = 1;
        }
        local_150 = (float)(iVar16 + iVar13);
        fVar19 = (float)iVar15;
        fVar27 = fVar19 - fVar27;
        local_14c = fVar27;
        FUN_14003c970(&local_110,0,&local_150);
        fVar24 = ((float)iVar16 / fVar23) * fVar24;
        local_148 = fVar24 + (float)iVar13;
        fVar25 = fVar19 - fVar4;
        local_144 = fVar25;
        if (pfStack_108 == local_100) {
          FUN_14003c970(&local_110,pfStack_108,&local_148);
        }
        else {
          *pfStack_108 = local_148;
          pfStack_108[1] = fVar25;
          pfStack_108 = pfStack_108 + 2;
        }
        fVar20 = (float)(iVar18 + (int)((float)iVar14 * fVar20));
        local_13c = fVar19 - fVar3;
        local_140 = fVar20;
        if (pfStack_108 == local_100) {
          FUN_14003c970(&local_110,pfStack_108,&local_140);
        }
        else {
          *pfStack_108 = fVar20;
          pfStack_108[1] = local_13c;
          pfStack_108 = pfStack_108 + 2;
        }
        local_138 = fVar24 + (float)iVar8;
        local_134 = fVar25;
        if (pfStack_108 == local_100) {
          FUN_14003c970(&local_110,pfStack_108,&local_138);
        }
        else {
          *pfStack_108 = local_138;
          pfStack_108[1] = fVar25;
          pfStack_108 = pfStack_108 + 2;
        }
        local_130 = (float)(iVar16 + iVar8);
        local_12c = fVar27;
        if (pfStack_108 == local_100) {
          FUN_14003c970(&local_110,pfStack_108,&local_130);
        }
        else {
          *pfStack_108 = local_130;
          pfStack_108[1] = fVar27;
          pfStack_108 = pfStack_108 + 2;
        }
        local_128 = ((float)iVar16 / fVar23) * _DAT_140398790 + fVar20;
        local_124 = fVar19 - fVar5;
        if (pfStack_108 == local_100) {
          FUN_14003c970(&local_110,pfStack_108,&local_128);
        }
        else {
          *pfStack_108 = local_128;
          pfStack_108[1] = local_124;
          pfStack_108 = pfStack_108 + 2;
        }
        plVar17 = local_1e8;
        fVar23 = DAT_1403987a8;
      }
      fVar24 = DAT_14039876c;
LAB_140052d18:
      fVar27 = DAT_14039878c;
      dVar22 = DAT_140398678;
      fVar19 = DAT_1403985ec;
      fVar20 = DAT_140398640;
switchD_140052597_caseD_4:
      local_f0 = 0;
      local_f8 = 0;
      uVar7 = GdipCreatePen1(0xffffffff);
      local_f0 = CONCAT44(local_f0._4_4_,uVar7);
      iVar8 = *(int *)(*plVar12 + 0x2c);
      bVar10 = false;
      if ((iVar8 == 3) || (iVar8 - 9U < 2)) {
        bVar10 = true;
      }
      uVar9 = 0xc000ff00;
      if (bVar10 != (*(int *)(*plVar12 + 0x30) == 1)) {
        uVar9 = 0xc0ff00ff;
      }
      local_118 = 0;
      GdipCreateSolidFill(uVar9,&local_118);
      puVar2 = *(undefined8 **)(param_2 + 8);
      iVar8 = GdipDrawPolygon(*puVar2,local_f8,local_110,(longlong)pfStack_108 - local_110 >> 3);
      uVar9 = local_118;
      if (iVar8 != 0) {
        *(int *)(puVar2 + 1) = iVar8;
      }
      puVar2 = *(undefined8 **)(param_2 + 8);
      local_1f8 = 0;
      iVar8 = GdipFillPolygon(*puVar2,local_118,local_110,(longlong)pfStack_108 - local_110 >> 3);
      if (iVar8 != 0) {
        *(int *)(puVar2 + 1) = iVar8;
      }
      GdipDeleteBrush(uVar9);
      GdipDeletePen(local_f8);
      if (local_110 != 0) {
        uVar11 = (longlong)local_100 - local_110 & 0xfffffffffffffff8;
        if (0xfff < uVar11) {
          if (0x1f < (local_110 - *(longlong *)(local_110 + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
            FUN_1402a2d34(*(longlong *)(local_110 + -8),uVar11 + 0x27);
          }
        }
        FUN_140004c40();
      }
    }
    else {
      (**(code **)(*local_120 + 0x10))(local_120,param_2,lVar1 + 0x58);
    }
    plVar12 = plVar12 + 2;
    if (plVar12 == plVar17) {
      return;
    }
  } while( true );
}


=== FUN_140052f00 140052f00

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140052f00(longlong *param_1,longlong param_2,undefined8 *param_3)

{
  longlong *plVar1;
  longlong lVar2;
  undefined8 *puVar3;
  double dVar4;
  double dVar5;
  double dVar6;
  undefined8 uVar7;
  int iVar8;
  longlong *plVar9;
  float fVar10;
  double dVar11;
  double dVar12;
  undefined1 auStack_a8 [32];
  float local_88;
  float local_80;
  undefined8 local_78;
  ulonglong local_70;
  
  dVar6 = DAT_140398678;
  dVar5 = DAT_140398660;
  dVar4 = DAT_140398638;
  local_70 = DAT_1403f19c0 ^ (ulonglong)auStack_a8;
  plVar1 = (longlong *)param_3[1];
  for (plVar9 = (longlong *)*param_3; plVar9 != plVar1; plVar9 = plVar9 + 2) {
    lVar2 = *plVar9;
    if ((((*(int *)(lVar2 + 0x24) == 8) && (*(int *)(lVar2 + 0x28) == 1)) &&
        (*(int *)(param_2 + 0x2c) <=
         *(int *)(*(longlong *)(*(longlong *)(lVar2 + 0x60) + -0x10) + 0x4c))) &&
       (*(int *)(lVar2 + 0x4c) <= *(int *)(param_2 + 0x30))) {
      local_78 = 0;
      GdipCreateSolidFill(0xac00ff00,&local_78);
      lVar2 = *plVar9;
      dVar11 = (double)(float)(((double)*(int *)(lVar2 + 0x3c) * dVar5 +
                               (double)*(int *)(lVar2 + 0x38)) * dVar4);
      fVar10 = floorf((float)((double)*(int *)(param_2 + 0x10) * (dVar6 - dVar11) +
                             (double)*(int *)(param_2 + 0x14) * dVar11));
      dVar11 = (double)(((float)*(int *)(lVar2 + 0x4c) - (float)*(int *)(param_2 + 0x20)) /
                       ((float)*(int *)(param_2 + 0x24) - (float)*(int *)(param_2 + 0x20)));
      dVar11 = (double)FUN_1402a8ee4((dVar6 - dVar11) * (double)*(int *)(param_2 + 0x18) +
                                     (double)*(int *)(param_2 + 0x1c) * dVar11);
      dVar12 = (double)(((float)*(int *)(*(longlong *)(*(longlong *)(*plVar9 + 0x60) + -0x10) + 0x4c
                                        ) - (float)*(int *)(param_2 + 0x20)) /
                       ((float)*(int *)(param_2 + 0x24) - (float)*(int *)(param_2 + 0x20)));
      dVar12 = (double)FUN_1402a8ee4((dVar6 - dVar12) * (double)*(int *)(param_2 + 0x18) +
                                     (double)*(int *)(param_2 + 0x1c) * dVar12);
      uVar7 = local_78;
      puVar3 = *(undefined8 **)(param_2 + 8);
      local_88 = (float)*(int *)((longlong)param_1 + 0x1c);
      local_80 = (float)((int)dVar11 - (int)dVar12);
      iVar8 = GdipFillRectangle(*puVar3,local_78,(float)((int)fVar10 - (int)param_1[4]),
                                (float)(int)dVar12);
      if (iVar8 != 0) {
        *(int *)(puVar3 + 1) = iVar8;
      }
      GdipDeleteBrush(uVar7);
    }
    else {
      (**(code **)(*param_1 + 0x18))(param_1,param_2,lVar2 + 0x58);
    }
  }
  return;
}


=== FUN_1400531b0 1400531b0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400531b0(longlong *param_1,longlong param_2,longlong *param_3)

{
  ulonglong uVar1;
  float fVar2;
  longlong lVar3;
  int *piVar4;
  undefined8 *puVar5;
  float fVar6;
  float fVar7;
  double dVar8;
  undefined8 uVar9;
  undefined8 uVar10;
  undefined4 uVar11;
  int iVar12;
  int *piVar13;
  longlong *plVar14;
  double dVar15;
  float fVar16;
  float fVar17;
  float fVar18;
  undefined1 auStack_198 [32];
  undefined4 local_178;
  float local_168;
  float local_164;
  float local_160;
  float local_15c;
  float local_158;
  float local_154;
  float local_150;
  float local_14c;
  longlong *local_148;
  undefined8 local_140;
  undefined1 local_138 [16];
  float *local_128;
  undefined1 local_120 [16];
  float *local_110;
  undefined1 local_108 [16];
  float *local_f8;
  undefined1 local_f0 [16];
  float *local_e0;
  undefined **local_d8;
  undefined8 uStack_d0;
  undefined8 local_c8;
  undefined **local_c0;
  undefined8 uStack_b8;
  undefined8 local_b0;
  ulonglong local_a8;
  
  dVar8 = DAT_140398678;
  fVar7 = DAT_140398620;
  fVar6 = DAT_14039860c;
  local_a8 = DAT_1403f19c0 ^ (ulonglong)auStack_198;
  plVar14 = (longlong *)*param_3;
  local_148 = (longlong *)param_3[1];
  if (plVar14 != local_148) {
    do {
      lVar3 = *plVar14;
      if ((((*(int *)(lVar3 + 0x24) == 9) && (*(int *)(lVar3 + 0x28) == 1)) &&
          (*(int *)(param_2 + 0x2c) <=
           *(int *)(*(longlong *)(*(longlong *)(lVar3 + 0x60) + -0x10) + 0x4c))) &&
         (*(int *)(lVar3 + 0x4c) <= *(int *)(param_2 + 0x30))) {
        if (*(longlong *)(lVar3 + 0x80) != 0) {
          uStack_d0 = 0;
          local_c8 = 0;
          local_d8 = Gdiplus::SolidBrush::vftable;
          local_140 = 0;
          uVar11 = GdipCreateSolidFill(0xac00ff00,&local_140);
          uVar9 = local_140;
          local_c8 = CONCAT44(local_c8._4_4_,uVar11);
          uStack_d0 = local_140;
          uStack_b8 = 0;
          local_b0 = 0;
          local_c0 = Gdiplus::SolidBrush::vftable;
          local_140 = 0;
          uVar11 = GdipCreateSolidFill(0x4000ff00,&local_140);
          uVar10 = local_140;
          local_b0 = CONCAT44(local_b0._4_4_,uVar11);
          local_138 = ZEXT816(0);
          local_e0 = (float *)0x0;
          local_110 = (float *)0x0;
          local_f8 = (float *)0x0;
          local_128 = (float *)0x0;
          fVar18 = (float)(*(int *)(param_2 + 0x14) - *(int *)(param_2 + 0x10));
          piVar4 = *(int **)(*(longlong *)(*plVar14 + 0x80) + 0x18);
          piVar13 = *(int **)(*(longlong *)(*plVar14 + 0x80) + 0x10);
          local_120 = local_138;
          local_108 = local_138;
          local_f0 = local_138;
          uStack_b8 = local_140;
          while( true ) {
            if (piVar13 == piVar4) break;
            dVar15 = (double)(((float)*piVar13 - (float)*(int *)(param_2 + 0x20)) /
                             ((float)*(int *)(param_2 + 0x24) - (float)*(int *)(param_2 + 0x20)));
            fVar16 = (float)((dVar8 - dVar15) * (double)*(int *)(param_2 + 0x18) +
                            (double)*(int *)(param_2 + 0x1c) * dVar15);
            fVar2 = (float)piVar13[1];
            fVar17 = (((float)piVar13[2] - fVar2) * fVar6 + fVar2) * fVar18 +
                     (float)*(int *)(param_2 + 0x10);
            local_168 = fVar2 * fVar18 + (float)*(int *)(param_2 + 0x10) + (float)(int)param_1[4];
            local_164 = fVar16;
            if ((float *)local_f0._8_8_ == local_e0) {
              FUN_14003c970(local_f0,local_f0._8_8_,&local_168);
            }
            else {
              *(float *)local_f0._8_8_ = local_168;
              *(float *)(local_f0._8_8_ + 4) = fVar16;
              local_f0._8_8_ = (float *)(local_f0._8_8_ + 8);
            }
            local_160 = (fVar18 * (float)piVar13[2] + (float)*(int *)(param_2 + 0x10)) -
                        (float)(int)param_1[4];
            local_15c = fVar16;
            if ((float *)local_120._8_8_ == local_110) {
              FUN_14003c970(local_120,local_120._8_8_,&local_160);
            }
            else {
              *(float *)local_120._8_8_ = local_160;
              *(float *)(local_120._8_8_ + 4) = fVar16;
              local_120._8_8_ = (float *)(local_120._8_8_ + 8);
            }
            local_158 = fVar17 + fVar7;
            local_154 = fVar16;
            if ((float *)local_108._8_8_ == local_f8) {
              FUN_14003c970(local_108,local_108._8_8_,&local_158);
            }
            else {
              *(float *)local_108._8_8_ = local_158;
              *(float *)(local_108._8_8_ + 4) = fVar16;
              local_108._8_8_ = (float *)(local_108._8_8_ + 8);
            }
            local_150 = fVar17 - fVar7;
            local_14c = fVar16;
            if ((float *)local_138._8_8_ == local_128) {
              FUN_14003c970(local_138,local_138._8_8_,&local_150);
            }
            else {
              *(float *)local_138._8_8_ = local_150;
              *(float *)(local_138._8_8_ + 4) = fVar16;
              local_138._8_8_ = (float *)(local_138._8_8_ + 8);
            }
            piVar13 = piVar13 + 9;
          }
          FUN_140055c80(local_120,local_120._8_8_,local_f0._8_8_,
                        (longlong)(local_f0._8_8_ - local_f0._0_8_) >> 3);
          FUN_140055c80(local_138,local_138._8_8_,local_108._8_8_,
                        (longlong)(local_108._8_8_ - local_108._0_8_) >> 3);
          puVar5 = *(undefined8 **)(param_2 + 8);
          local_178 = 0;
          iVar12 = GdipFillPolygon(*puVar5,uVar10,local_120._0_8_,
                                   (longlong)(local_120._8_8_ - local_120._0_8_) >> 3);
          if (iVar12 != 0) {
            *(int *)(puVar5 + 1) = iVar12;
          }
          puVar5 = *(undefined8 **)(param_2 + 8);
          local_178 = 0;
          iVar12 = GdipFillPolygon(*puVar5,uVar9,local_138._0_8_,
                                   (longlong)(local_138._8_8_ - local_138._0_8_) >> 3);
          if (iVar12 != 0) {
            *(int *)(puVar5 + 1) = iVar12;
          }
          if (local_138._0_8_ != 0) {
            uVar1 = ((longlong)local_128 - local_138._0_8_ >> 3) * 8;
            if (0xfff < uVar1) {
              if (0x1f < (local_138._0_8_ - *(longlong *)(local_138._0_8_ + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
                FUN_1402a2d34(*(longlong *)(local_138._0_8_ + -8),uVar1 + 0x27);
              }
            }
            FUN_140004c40();
            local_138 = ZEXT816(0);
            local_128 = (float *)0x0;
          }
          if (local_108._0_8_ != 0) {
            uVar1 = ((longlong)local_f8 - local_108._0_8_ >> 3) * 8;
            if (0xfff < uVar1) {
              if (0x1f < (local_108._0_8_ - *(longlong *)(local_108._0_8_ + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
                FUN_1402a2d34(*(longlong *)(local_108._0_8_ + -8),uVar1 + 0x27);
              }
            }
            FUN_140004c40();
            local_108 = ZEXT816(0);
            local_f8 = (float *)0x0;
          }
          if (local_120._0_8_ != 0) {
            uVar1 = ((longlong)local_110 - local_120._0_8_ >> 3) * 8;
            if (0xfff < uVar1) {
              if (0x1f < (local_120._0_8_ - *(longlong *)(local_120._0_8_ + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
                FUN_1402a2d34(*(longlong *)(local_120._0_8_ + -8),uVar1 + 0x27);
              }
            }
            FUN_140004c40();
            local_120 = ZEXT816(0);
            local_110 = (float *)0x0;
          }
          if (local_f0._0_8_ != 0) {
            uVar1 = ((longlong)local_e0 - local_f0._0_8_ >> 3) * 8;
            if (0xfff < uVar1) {
              if (0x1f < (local_f0._0_8_ - *(longlong *)(local_f0._0_8_ + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
                FUN_1402a2d34(*(longlong *)(local_f0._0_8_ + -8),uVar1 + 0x27);
              }
            }
            FUN_140004c40();
            local_f0 = ZEXT816(0);
            local_e0 = (float *)0x0;
          }
          GdipDeleteBrush(uVar10);
          GdipDeleteBrush(uVar9);
        }
      }
      else {
        (**(code **)(*param_1 + 0x20))(param_1,param_2,lVar3 + 0x58);
      }
      plVar14 = plVar14 + 2;
    } while (plVar14 != local_148);
  }
  return;
}


=== FUN_140053790 140053790

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140053790(longlong param_1,longlong param_2)

{
  ulonglong uVar1;
  uint uVar2;
  longlong *plVar3;
  longlong lVar4;
  int *piVar5;
  undefined8 *puVar6;
  bool bVar7;
  float fVar8;
  float fVar9;
  double dVar10;
  undefined8 uVar11;
  int iVar12;
  undefined4 uVar13;
  int iVar14;
  int *piVar15;
  float *pfVar16;
  longlong *plVar17;
  double dVar18;
  float fVar19;
  float fVar20;
  float fVar21;
  float fVar22;
  float fVar23;
  undefined1 auStack_168 [32];
  float local_148;
  float local_138;
  float local_134;
  float local_130;
  float local_12c;
  float local_128;
  float local_124;
  float local_120;
  float local_11c;
  undefined4 local_118 [2];
  undefined8 local_110;
  longlong local_108;
  float *pfStack_100;
  float *local_f8;
  longlong local_f0;
  float *pfStack_e8;
  float *local_e0;
  undefined8 local_d8;
  undefined8 local_d0;
  undefined8 local_c8;
  undefined8 local_c0;
  undefined **local_b8;
  undefined8 uStack_b0;
  undefined8 local_a8;
  ulonglong local_a0;
  
  dVar10 = DAT_140398678;
  fVar9 = DAT_140398620;
  fVar8 = DAT_14039860c;
  local_a0 = DAT_1403f19c0 ^ (ulonglong)auStack_168;
  plVar17 = *(longlong **)(*(longlong *)(param_1 + 0x28) + 0x328);
  plVar3 = *(longlong **)(*(longlong *)(param_1 + 0x28) + 0x330);
  do {
    if (plVar17 == plVar3) {
      return;
    }
    lVar4 = *plVar17;
    if ((((*(int *)(lVar4 + 0x24) == 10) && (*(int *)(lVar4 + 0x28) == 1)) &&
        (*(int *)(param_2 + 0x2c) <=
         *(int *)(*(longlong *)(*(longlong *)(lVar4 + 0x60) + -0x10) + 0x4c))) &&
       (((*(int *)(lVar4 + 0x4c) <= *(int *)(param_2 + 0x30) && (*(longlong *)(lVar4 + 0x80) != 0))
        && (*(int *)(lVar4 + 0x34) != 0x23)))) {
      uStack_b0 = 0;
      local_a8 = 0;
      local_b8 = Gdiplus::SolidBrush::vftable;
      local_110 = 0;
      iVar12 = GdipCreateSolidFill(0,&local_110);
      uVar11 = local_110;
      uStack_b0 = local_110;
      local_a8._0_4_ = iVar12;
      if (*(int *)(*plVar17 + 0x34) - 1U < 0xf) {
        uVar2 = *(uint *)(&DAT_140348da4 + (longlong)*(int *)(*plVar17 + 0x34) * 4);
        iVar12 = GdipSetSolidFillColor
                           (local_110,
                            ((uVar2 & 0xff | 0xffffff00) << 8 | (uVar2 & 0xffff) >> 8) << 8 |
                            uVar2 >> 0x10 & 0xff);
        if (iVar12 != 0) {
          local_a8._0_4_ = iVar12;
        }
      }
      else {
        iVar14 = GdipSetSolidFillColor(local_110,0xffff00bb);
        local_a8._0_4_ = iVar12;
        if (iVar14 != 0) {
          local_a8._0_4_ = iVar14;
        }
      }
      fVar23 = (float)(*(int *)(param_2 + 0x14) - *(int *)(param_2 + 0x10));
      if (*(int *)(*plVar17 + 0x30) == 4) {
        GdipGetSolidFillColor(uVar11,local_118);
        local_c0 = 0;
        local_c8 = 0;
        uVar13 = GdipCreatePen1(local_118[0],fVar9,0,&local_c8);
        local_c0 = CONCAT44(local_c0._4_4_,uVar13);
        local_d0 = 0;
        local_d8 = 0;
        uVar13 = GdipCreatePath(0,&local_d8);
        local_d0 = CONCAT44(local_d0._4_4_,uVar13);
        bVar7 = true;
        piVar5 = *(int **)(*(longlong *)(*plVar17 + 0x80) + 0x18);
        fVar20 = 0.0;
        fVar22 = 0.0;
        for (piVar15 = *(int **)(*(longlong *)(*plVar17 + 0x80) + 0x10); piVar15 != piVar5;
            piVar15 = piVar15 + 9) {
          dVar18 = (double)(((float)*piVar15 - (float)*(int *)(param_2 + 0x20)) /
                           ((float)*(int *)(param_2 + 0x24) - (float)*(int *)(param_2 + 0x20)));
          fVar21 = (float)((dVar10 - dVar18) * (double)*(int *)(param_2 + 0x18) +
                          (double)*(int *)(param_2 + 0x1c) * dVar18);
          fVar19 = (((float)piVar15[2] - (float)piVar15[1]) * fVar8 + (float)piVar15[1]) * fVar23 +
                   (float)*(int *)(param_2 + 0x10);
          if (bVar7) {
            bVar7 = false;
          }
          else {
            local_148 = fVar21;
            iVar14 = GdipAddPathLine(local_d8,fVar22,fVar20,fVar19);
            iVar12 = (int)local_d0;
            if (iVar14 != 0) {
              iVar12 = iVar14;
            }
            local_d0 = CONCAT44(local_d0._4_4_,iVar12);
          }
          fVar20 = fVar21;
          fVar22 = fVar19;
        }
        puVar6 = *(undefined8 **)(param_2 + 8);
        iVar12 = GdipDrawPath(*puVar6,local_c8,local_d8);
        if (iVar12 != 0) {
          *(int *)(puVar6 + 1) = iVar12;
        }
        GdipDeletePath(local_d8);
        GdipDeletePen(local_c8);
      }
      else {
        local_f0 = 0;
        pfStack_e8 = (float *)0x0;
        local_e0 = (float *)0x0;
        local_108 = 0;
        pfStack_100 = (float *)0x0;
        local_f8 = (float *)0x0;
        lVar4 = *(longlong *)(*plVar17 + 0x80);
        piVar5 = *(int **)(lVar4 + 0x18);
        piVar15 = *(int **)(lVar4 + 0x10);
        if (piVar15 != piVar5) {
          do {
            dVar18 = (double)(((float)*piVar15 - (float)*(int *)(param_2 + 0x20)) /
                             ((float)*(int *)(param_2 + 0x24) - (float)*(int *)(param_2 + 0x20)));
            fVar22 = (float)((dVar10 - dVar18) * (double)*(int *)(param_2 + 0x18) +
                            (double)*(int *)(param_2 + 0x1c) * dVar18);
            fVar20 = (((float)piVar15[2] - (float)piVar15[1]) * fVar8 + (float)piVar15[1]) * fVar23
                     + (float)*(int *)(param_2 + 0x10);
            if (*(int *)(*plVar17 + 0x30) == 5) {
              local_124 = fVar22 + fVar9;
              local_128 = fVar20;
              if (pfStack_e8 == local_e0) {
                FUN_14003c970(&local_f0,pfStack_e8,&local_128);
              }
              else {
                *pfStack_e8 = fVar20;
                pfStack_e8[1] = local_124;
                pfStack_e8 = pfStack_e8 + 2;
              }
              local_11c = fVar22 - fVar9;
              local_120 = fVar20;
              if (pfStack_100 == local_f8) {
                pfVar16 = &local_120;
                goto LAB_140053c3e;
              }
              *pfStack_100 = fVar20;
              pfStack_100[1] = local_11c;
              pfStack_100 = pfStack_100 + 2;
            }
            else {
              local_138 = fVar20 + fVar9;
              local_134 = fVar22;
              if (pfStack_e8 == local_e0) {
                FUN_14003c970(&local_f0,pfStack_e8,&local_138);
              }
              else {
                *pfStack_e8 = local_138;
                pfStack_e8[1] = fVar22;
                pfStack_e8 = pfStack_e8 + 2;
              }
              local_130 = fVar20 - fVar9;
              local_12c = fVar22;
              if (pfStack_100 == local_f8) {
                pfVar16 = &local_130;
LAB_140053c3e:
                FUN_14003c970(&local_108,pfStack_100,pfVar16);
              }
              else {
                *pfStack_100 = local_130;
                pfStack_100[1] = fVar22;
                pfStack_100 = pfStack_100 + 2;
              }
            }
            piVar15 = piVar15 + 9;
          } while (piVar15 != piVar5);
        }
        FUN_140055c80(&local_108,pfStack_100,pfStack_e8,(longlong)pfStack_e8 - local_f0 >> 3);
        puVar6 = *(undefined8 **)(param_2 + 8);
        local_148 = 0.0;
        iVar12 = GdipFillPolygon(*puVar6,uVar11,local_108,(longlong)pfStack_100 - local_108 >> 3);
        if (iVar12 != 0) {
          *(int *)(puVar6 + 1) = iVar12;
        }
        if (local_108 != 0) {
          uVar1 = ((longlong)local_f8 - local_108 >> 3) * 8;
          if (0xfff < uVar1) {
            if (0x1f < (local_108 - *(longlong *)(local_108 + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
              FUN_1402a2d34(*(longlong *)(local_108 + -8),uVar1 + 0x27);
            }
          }
          FUN_140004c40();
          local_108 = 0;
          pfStack_100 = (float *)0x0;
          local_f8 = (float *)0x0;
        }
        if (local_f0 != 0) {
          uVar1 = ((longlong)local_e0 - local_f0 >> 3) * 8;
          if (0xfff < uVar1) {
            if (0x1f < (local_f0 - *(longlong *)(local_f0 + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
              FUN_1402a2d34(*(longlong *)(local_f0 + -8),uVar1 + 0x27);
            }
          }
          FUN_140004c40();
        }
      }
      GdipDeleteBrush(uVar11);
    }
    plVar17 = plVar17 + 2;
  } while( true );
}


=== FUN_140053dd0 140053dd0

void FUN_140053dd0(longlong *param_1,longlong param_2,undefined8 *param_3)

{
  int iVar1;
  longlong *plVar2;
  longlong lVar3;
  longlong *plVar4;
  longlong *plVar5;
  longlong *plVar6;
  
  plVar2 = (longlong *)param_3[1];
  for (plVar6 = (longlong *)*param_3; plVar6 != plVar2; plVar6 = plVar6 + 2) {
    lVar3 = *plVar6;
    if ((*(int *)(lVar3 + 0x24) - 8U < 2) && (*(int *)(lVar3 + 0x28) == 1)) {
      plVar4 = *(longlong **)(lVar3 + 0x60);
      for (plVar5 = *(longlong **)(lVar3 + 0x58); plVar5 != plVar4; plVar5 = plVar5 + 2) {
        iVar1 = *(int *)(*plVar5 + 0x4c);
        if (((*(int *)(param_2 + 0x2c) <= iVar1) && (iVar1 <= *(int *)(param_2 + 0x30))) &&
           ((iVar1 = *(int *)(*plVar5 + 0x28), iVar1 == 2 || (iVar1 == 5)))) {
          (**(code **)(*param_1 + 0x38))(param_1,param_2,plVar5,0,0,0);
        }
      }
    }
    else {
      (**(code **)(*param_1 + 0x30))(param_1,param_2,lVar3 + 0x58);
    }
  }
  return;
}


=== FUN_140053ec0 140053ec0

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_140053ec0(undefined8 param_1,longlong param_2,longlong *param_3,float param_4,float param_5
                  ,int param_6)

{
  int iVar1;
  int iVar2;
  longlong lVar3;
  undefined8 *puVar4;
  double dVar5;
  int iVar6;
  undefined8 uVar7;
  undefined8 uVar8;
  float fVar9;
  float fVar10;
  double dVar11;
  
  dVar5 = DAT_140398678;
  dVar11 = DAT_140398638;
  lVar3 = *param_3;
  iVar6 = *(int *)(lVar3 + 0x24);
  switch(iVar6) {
  case 1:
    break;
  case 2:
    break;
  case 3:
    break;
  case 4:
    break;
  case 5:
    break;
  case 6:
    break;
  case 7:
    break;
  case 8:
  case 9:
    if (iVar6 != 10) break;
    goto LAB_140053f68;
  case 10:
    goto LAB_140053f68;
  default:
    goto LAB_140054415;
  }
  param_4 = (float)*(int *)(lVar3 + 0x38);
LAB_140053f68:
  iVar1 = *(int *)(param_2 + 0x10);
  iVar2 = *(int *)(param_2 + 0x14);
  fVar9 = floorf((float)((DAT_140398678 - (double)(float)((double)param_4 * DAT_140398638)) *
                         (double)iVar1 +
                        (double)iVar2 * (double)(float)((double)param_4 * DAT_140398638)));
  fVar9 = fVar9 + DAT_140398620;
  if (iVar6 != 10) {
    param_5 = (float)(*(int *)(lVar3 + 0x3c) + *(int *)(lVar3 + 0x38));
  }
  fVar10 = ceilf((float)((dVar5 - (double)(float)((double)param_5 * dVar11)) * (double)iVar1 +
                        (double)iVar2 * (double)(float)((double)param_5 * dVar11)));
  dVar11 = (double)((int)fVar10 - (int)fVar9) * _DAT_140398648;
  floor(dVar11);
  ceil(dVar11);
  if (iVar6 != 10) {
    param_6 = *(int *)(lVar3 + 0x4c);
  }
  dVar11 = (double)(((float)param_6 - (float)*(int *)(param_2 + 0x20)) /
                   ((float)*(int *)(param_2 + 0x24) - (float)*(int *)(param_2 + 0x20)));
  FUN_1402a8ee4((double)*(int *)(param_2 + 0x18) * (dVar5 - dVar11) +
                (double)*(int *)(param_2 + 0x1c) * dVar11);
  uVar8 = 0;
  puVar4 = *(undefined8 **)(param_2 + 8);
  if (*(longlong *)(param_2 + 0x38) == 0) {
    uVar7 = uVar8;
  }
  else {
    uVar7 = *(undefined8 *)(*(longlong *)(param_2 + 0x38) + 8);
  }
  iVar6 = GdipDrawImageRectRect(*puVar4,uVar7,(float)(int)fVar9);
  if (iVar6 != 0) {
    *(int *)(puVar4 + 1) = iVar6;
  }
  puVar4 = *(undefined8 **)(param_2 + 8);
  if (*(longlong *)(param_2 + 0x38) == 0) {
    uVar7 = uVar8;
  }
  else {
    uVar7 = *(undefined8 *)(*(longlong *)(param_2 + 0x38) + 8);
  }
  iVar6 = GdipDrawImageRectRect(*puVar4,uVar7);
  if (iVar6 != 0) {
    *(int *)(puVar4 + 1) = iVar6;
  }
  puVar4 = *(undefined8 **)(param_2 + 8);
  if (*(longlong *)(param_2 + 0x38) == 0) {
    uVar7 = uVar8;
  }
  else {
    uVar7 = *(undefined8 *)(*(longlong *)(param_2 + 0x38) + 8);
  }
  iVar6 = GdipDrawImageRectRect(*puVar4,uVar7);
  if (iVar6 != 0) {
    *(int *)(puVar4 + 1) = iVar6;
  }
  puVar4 = *(undefined8 **)(param_2 + 8);
  if (*(longlong *)(param_2 + 0x38) == 0) {
    uVar7 = uVar8;
  }
  else {
    uVar7 = *(undefined8 *)(*(longlong *)(param_2 + 0x38) + 8);
  }
  iVar6 = GdipDrawImageRectRect(*puVar4,uVar7);
  if (iVar6 != 0) {
    *(int *)(puVar4 + 1) = iVar6;
  }
  puVar4 = *(undefined8 **)(param_2 + 8);
  if (*(longlong *)(param_2 + 0x38) != 0) {
    uVar8 = *(undefined8 *)(*(longlong *)(param_2 + 0x38) + 8);
  }
  iVar6 = GdipDrawImageRectRect(*puVar4,uVar8);
  if (iVar6 != 0) {
    *(int *)(puVar4 + 1) = iVar6;
  }
LAB_140054415:
  return;
}


=== FUN_140054450 140054450

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140054450(longlong param_1,longlong param_2,longlong *param_3)

{
  ulonglong uVar1;
  int iVar2;
  longlong lVar3;
  undefined8 *puVar4;
  bool bVar5;
  float fVar6;
  undefined4 uVar7;
  undefined8 uVar8;
  int iVar9;
  undefined4 uVar10;
  int *piVar11;
  float *pfVar12;
  float *pfVar13;
  int iVar14;
  float *pfVar15;
  int *piVar16;
  float *pfVar17;
  float fVar18;
  float fVar19;
  float fVar20;
  double dVar21;
  double dVar22;
  float fVar23;
  float fVar24;
  float fVar25;
  float fVar26;
  float fVar27;
  undefined1 auStack_1c8 [32];
  int local_1a8;
  int local_1a0;
  undefined8 local_198;
  int *local_190;
  float local_188;
  float local_184;
  float local_180;
  float local_17c;
  float local_178;
  float local_174;
  float local_170;
  float local_16c;
  float local_168;
  float local_164;
  float local_160;
  float local_15c;
  float local_158;
  float local_154;
  undefined8 local_150;
  float *local_148;
  float *pfStack_140;
  float *local_138;
  float *local_130;
  float *pfStack_128;
  float *local_120;
  float *local_118;
  float *pfStack_110;
  float *local_108;
  float *local_100;
  float *pfStack_f8;
  float *local_f0;
  undefined **local_e8;
  undefined8 uStack_e0;
  undefined8 local_d8;
  ulonglong local_d0;
  
  dVar21 = DAT_140398678;
  local_d0 = DAT_1403f19c0 ^ (ulonglong)auStack_1c8;
  lVar3 = *param_3;
  local_198 = param_3;
  if (*(int *)(lVar3 + 0x24) == 5) {
    iVar9 = *(int *)(lVar3 + 0x38);
    dVar22 = (double)(float)((double)iVar9 * DAT_140398638);
    iVar14 = *(int *)(param_2 + 0x10);
    iVar2 = *(int *)(param_2 + 0x14);
    fVar18 = floorf((float)((DAT_140398678 - dVar22) * (double)iVar14 + (double)iVar2 * dVar22));
    fVar6 = DAT_140398620;
    fVar18 = fVar18 + DAT_140398620;
    dVar22 = (double)(float)((double)(*(int *)(lVar3 + 0x3c) + iVar9) * DAT_140398638);
    fVar19 = ceilf((float)((dVar21 - dVar22) * (double)iVar14 + (double)iVar2 * dVar22));
    dVar22 = (double)(((float)*(int *)(lVar3 + 0x4c) - (float)*(int *)(param_2 + 0x20)) /
                     ((float)*(int *)(param_2 + 0x24) - (float)*(int *)(param_2 + 0x20)));
    dVar21 = (double)FUN_1402a8ee4((dVar21 - dVar22) * (double)*(int *)(param_2 + 0x18) +
                                   (double)*(int *)(param_2 + 0x1c) * dVar22);
    dVar22 = (double)FUN_1402a8ee4(*(longlong *)(*local_198 + 0x60),
                                   SUB84((double)*(int *)(param_2 + 0x18),0),
                                   (double)*(int *)(param_2 + 0x1c) *
                                   (double)(((float)*(int *)(*(longlong *)
                                                              (*(longlong *)(*local_198 + 0x60) +
                                                              -0x10) + 0x4c) -
                                            (float)*(int *)(param_2 + 0x20)) /
                                           ((float)*(int *)(param_2 + 0x24) -
                                           (float)*(int *)(param_2 + 0x20))));
    lVar3 = *(longlong *)(param_2 + 0x48);
    iVar9 = GdipResetLineTransform(*(undefined8 *)(lVar3 + 8));
    if (iVar9 != 0) {
      *(int *)(lVar3 + 0x10) = iVar9;
    }
    lVar3 = *(longlong *)(param_2 + 0x48);
    iVar9 = GdipRotateLineTransform(*(undefined8 *)(lVar3 + 8),DAT_1403987c4,0);
    if (iVar9 != 0) {
      *(int *)(lVar3 + 0x10) = iVar9;
    }
    lVar3 = *(longlong *)(param_2 + 0x48);
    iVar14 = (int)dVar21 - (int)dVar22;
    fVar23 = (float)iVar14;
    iVar9 = GdipTranslateLineTransform
                      (*(undefined8 *)(lVar3 + 8),fVar23 * DAT_14039860c + (float)(int)dVar21,0,0);
    if (iVar9 != 0) {
      *(int *)(lVar3 + 0x10) = iVar9;
    }
    lVar3 = *(longlong *)(param_2 + 0x48);
    iVar9 = GdipScaleLineTransform(*(undefined8 *)(lVar3 + 8),fVar23,fVar6,0);
    if (iVar9 != 0) {
      *(int *)(lVar3 + 0x10) = iVar9;
    }
    puVar4 = *(undefined8 **)(param_2 + 8);
    local_1a8 = (int)(fVar19 - fVar6) - (int)fVar18;
    local_1a0 = iVar14;
    iVar9 = GdipFillRectangleI(*puVar4,*(undefined8 *)(*(longlong *)(param_2 + 0x48) + 8),
                               (int)fVar18,(int)dVar22);
    if (iVar9 != 0) {
      *(int *)(puVar4 + 1) = iVar9;
    }
  }
  else if ((*(int *)(lVar3 + 0x24) == 6) && (*(longlong *)(lVar3 + 0x80) != 0)) {
    uStack_e0 = 0;
    local_d8 = 0;
    local_e8 = Gdiplus::SolidBrush::vftable;
    local_150 = 0;
    uVar10 = GdipCreateSolidFill(0xff00ffff,&local_150);
    uVar7 = DAT_1403987c4;
    dVar21 = DAT_140398678;
    fVar18 = DAT_140398620;
    fVar6 = DAT_14039860c;
    local_d8 = CONCAT44(local_d8._4_4_,uVar10);
    uStack_e0 = local_150;
    bVar5 = true;
    fVar19 = 0.0;
    local_100 = (float *)0x0;
    pfStack_f8 = (float *)0x0;
    local_f0 = (float *)0x0;
    local_118 = (float *)0x0;
    pfStack_110 = (float *)0x0;
    local_108 = (float *)0x0;
    local_130 = (float *)0x0;
    pfStack_128 = (float *)0x0;
    local_120 = (float *)0x0;
    local_148 = (float *)0x0;
    pfStack_140 = (float *)0x0;
    local_138 = (float *)0x0;
    piVar11 = *(int **)(*(longlong *)(*param_3 + 0x80) + 0x18);
    piVar16 = *(int **)(*(longlong *)(*param_3 + 0x80) + 0x10);
    pfVar12 = (float *)0x0;
    pfVar17 = (float *)0x0;
    local_190 = piVar11;
    if (piVar16 != piVar11) {
      pfVar15 = (float *)(piVar16 + -7);
      pfVar13 = (float *)0x0;
      do {
        fVar23 = (float)*(int *)(param_2 + 0x20);
        if (bVar5) {
          bVar5 = false;
          dVar22 = (double)(((float)*piVar16 - fVar23) / ((float)*(int *)(param_2 + 0x24) - fVar23))
          ;
          fVar19 = (float)((dVar21 - dVar22) * (double)*(int *)(param_2 + 0x18) +
                          (double)*(int *)(param_2 + 0x1c) * dVar22);
        }
        else {
          fVar20 = (float)*(int *)(param_2 + 0x24) - fVar23;
          dVar22 = (double)(((float)(int)pfVar15[-2] - fVar23) / fVar20);
          fVar26 = (float)((dVar21 - dVar22) * (double)*(int *)(param_2 + 0x18) +
                          (double)*(int *)(param_2 + 0x1c) * dVar22);
          dVar22 = (double)(((float)(int)pfVar15[0xb] - fVar23) / fVar20);
          fVar27 = (float)((dVar21 - dVar22) * (double)*(int *)(param_2 + 0x18) +
                          (double)*(int *)(param_2 + 0x1c) * dVar22);
          fVar25 = (float)(*(int *)(param_2 + 0x14) - *(int *)(param_2 + 0x10));
          fVar23 = pfVar15[-1];
          fVar20 = (float)*(int *)(param_2 + 0x10);
          fVar24 = ((*pfVar15 - fVar23) * fVar6 + fVar23) * fVar25 + fVar20;
          local_188 = fVar23 * fVar25 + fVar20 + fVar18;
          local_184 = fVar26;
          if (pfVar13 == local_f0) {
            FUN_14003c970(&local_100,local_188,&local_188);
          }
          else {
            *pfVar13 = local_188;
            pfVar13[1] = fVar26;
            pfStack_f8 = pfStack_f8 + 2;
          }
          local_180 = (fVar25 * *pfVar15 + (float)*(int *)(param_2 + 0x10)) - fVar18;
          local_17c = fVar26;
          if (pfStack_110 == local_108) {
            FUN_14003c970(&local_118,pfStack_110,&local_180);
          }
          else {
            *pfStack_110 = local_180;
            pfStack_110[1] = fVar26;
            pfStack_110 = pfStack_110 + 2;
          }
          local_178 = (float)*(int *)(param_1 + 0x20) + fVar24;
          local_174 = fVar26;
          if (pfStack_128 == local_120) {
            FUN_14003c970(&local_130,pfStack_128,&local_178);
          }
          else {
            *pfStack_128 = local_178;
            pfStack_128[1] = fVar26;
            pfStack_128 = pfStack_128 + 2;
          }
          local_170 = fVar24 - (float)*(int *)(param_1 + 0x20);
          local_16c = fVar26;
          if (pfStack_140 == local_138) {
            FUN_14003c970(&local_148,pfStack_140,&local_170);
          }
          else {
            *pfStack_140 = local_170;
            pfStack_140[1] = fVar26;
            pfStack_140 = pfStack_140 + 2;
          }
          if (*(char *)(pfVar15 + 0xe) != '\0') {
            lVar3 = *(longlong *)(param_2 + 0x40);
            iVar9 = GdipResetLineTransform(*(undefined8 *)(lVar3 + 8));
            if (iVar9 != 0) {
              *(int *)(lVar3 + 0x10) = iVar9;
            }
            lVar3 = *(longlong *)(param_2 + 0x40);
            iVar9 = GdipRotateLineTransform(*(undefined8 *)(lVar3 + 8),uVar7,0);
            if (iVar9 != 0) {
              *(int *)(lVar3 + 0x10) = iVar9;
            }
            lVar3 = *(longlong *)(param_2 + 0x40);
            fVar19 = fVar19 - fVar27;
            iVar9 = GdipTranslateLineTransform
                              (*(undefined8 *)(lVar3 + 8),fVar19 * fVar6 + fVar27,0,0);
            if (iVar9 != 0) {
              *(int *)(lVar3 + 0x10) = iVar9;
            }
            lVar3 = *(longlong *)(param_2 + 0x40);
            iVar9 = GdipScaleLineTransform(*(undefined8 *)(lVar3 + 8),fVar19,fVar18,0);
            if (iVar9 != 0) {
              *(int *)(lVar3 + 0x10) = iVar9;
            }
            dVar22 = (double)(((float)*piVar16 - (float)*(int *)(param_2 + 0x20)) /
                             ((float)*(int *)(param_2 + 0x24) - (float)*(int *)(param_2 + 0x20)));
            fVar20 = (float)((dVar21 - dVar22) * (double)*(int *)(param_2 + 0x18) +
                            (double)*(int *)(param_2 + 0x1c) * dVar22);
            fVar19 = pfVar15[8];
            fVar23 = ((pfVar15[9] - fVar19) * fVar6 + fVar19) * fVar25 +
                     (float)*(int *)(param_2 + 0x10);
            local_168 = fVar19 * fVar25 + (float)*(int *)(param_2 + 0x10) + fVar18;
            local_164 = fVar20;
            if (pfStack_f8 == local_f0) {
              FUN_14003c970(&local_100,pfStack_f8,&local_168);
            }
            else {
              *pfStack_f8 = local_168;
              pfStack_f8[1] = fVar20;
              pfStack_f8 = pfStack_f8 + 2;
            }
            local_160 = (fVar25 * pfVar15[9] + (float)*(int *)(param_2 + 0x10)) - fVar18;
            local_15c = fVar20;
            if (pfStack_110 == local_108) {
              FUN_14003c970(&local_118,pfStack_110,&local_160);
            }
            else {
              *pfStack_110 = local_160;
              pfStack_110[1] = fVar20;
              pfStack_110 = pfStack_110 + 2;
            }
            local_158 = (float)*(int *)(param_1 + 0x20) + fVar23;
            local_154 = fVar20;
            if (pfStack_128 == local_120) {
              FUN_14003c970(&local_130,pfStack_128,&local_158);
            }
            else {
              *pfStack_128 = local_158;
              pfStack_128[1] = fVar20;
              pfStack_128 = pfStack_128 + 2;
            }
            fVar23 = fVar23 - (float)*(int *)(param_1 + 0x20);
            local_198 = (longlong *)CONCAT44(fVar20,fVar23);
            if (pfStack_140 == local_138) {
              FUN_14003c970(&local_148,pfStack_140,&local_198);
            }
            else {
              *pfStack_140 = fVar23;
              pfStack_140[1] = fVar20;
              pfStack_140 = pfStack_140 + 2;
            }
            FUN_140055c80(&local_118,pfStack_110,pfStack_f8,
                          (longlong)pfStack_f8 - (longlong)local_100 >> 3);
            FUN_140055c80(&local_148,pfStack_140,pfStack_128,
                          (longlong)pfStack_128 - (longlong)local_130 >> 3);
            puVar4 = *(undefined8 **)(param_2 + 8);
            local_1a8 = 0;
            iVar9 = GdipFillPolygon(*puVar4,*(undefined8 *)(*(longlong *)(param_2 + 0x40) + 8));
            if (iVar9 != 0) {
              *(int *)(puVar4 + 1) = iVar9;
            }
            if (*(int *)(*param_3 + 0x34) != 0x23) {
              puVar4 = *(undefined8 **)(param_2 + 8);
              local_1a8 = 0;
              iVar9 = GdipFillPolygon(*puVar4,local_150);
              if (iVar9 != 0) {
                *(int *)(puVar4 + 1) = iVar9;
              }
            }
            if (local_100 != pfStack_f8) {
              pfStack_f8 = local_100;
            }
            if (local_118 != pfStack_110) {
              pfStack_110 = local_118;
            }
            if (local_130 != pfStack_128) {
              pfStack_128 = local_130;
            }
            if (local_148 != pfStack_140) {
              pfStack_140 = local_148;
            }
            dVar22 = (double)(((float)*piVar16 - (float)*(int *)(param_2 + 0x20)) /
                             ((float)*(int *)(param_2 + 0x24) - (float)*(int *)(param_2 + 0x20)));
            fVar19 = (float)((dVar21 - dVar22) * (double)*(int *)(param_2 + 0x18) +
                            (double)*(int *)(param_2 + 0x1c) * dVar22);
          }
          piVar11 = local_190;
          pfVar12 = local_130;
          pfVar13 = pfStack_f8;
          pfVar17 = local_148;
        }
        piVar16 = piVar16 + 9;
        pfVar15 = pfVar15 + 9;
      } while (piVar16 != piVar11);
    }
    uVar8 = local_150;
    if (pfVar17 != (float *)0x0) {
      uVar1 = ((longlong)local_138 - (longlong)pfVar17 >> 3) * 8;
      pfVar15 = pfVar17;
      if (0xfff < uVar1) {
        pfVar15 = *(float **)(pfVar17 + -2);
        if (0x1f < (ulonglong)((longlong)pfVar17 + (-8 - (longlong)pfVar15))) {
                    /* WARNING: Subroutine does not return */
          FUN_1402a2d34(pfVar12,uVar1 + 0x27);
        }
      }
      FUN_140004c40(pfVar15);
      local_148 = (float *)0x0;
      pfStack_140 = (float *)0x0;
      local_138 = (float *)0x0;
      pfVar12 = local_130;
    }
    if (pfVar12 != (float *)0x0) {
      uVar1 = ((longlong)local_120 - (longlong)pfVar12 >> 3) * 8;
      if (0xfff < uVar1) {
        if (0x1f < (ulonglong)((longlong)pfVar12 + (-8 - *(longlong *)(pfVar12 + -2)))) {
                    /* WARNING: Subroutine does not return */
          FUN_1402a2d34(*(longlong *)(pfVar12 + -2),uVar1 + 0x27);
        }
      }
      FUN_140004c40();
      local_130 = (float *)0x0;
      pfStack_128 = (float *)0x0;
      local_120 = (float *)0x0;
    }
    if (local_118 != (float *)0x0) {
      uVar1 = ((longlong)local_108 - (longlong)local_118 >> 3) * 8;
      if (0xfff < uVar1) {
        if (0x1f < (ulonglong)((longlong)local_118 + (-8 - *(longlong *)(local_118 + -2)))) {
                    /* WARNING: Subroutine does not return */
          FUN_1402a2d34(*(longlong *)(local_118 + -2),uVar1 + 0x27);
        }
      }
      FUN_140004c40();
      local_118 = (float *)0x0;
      pfStack_110 = (float *)0x0;
      local_108 = (float *)0x0;
    }
    if (local_100 != (float *)0x0) {
      uVar1 = ((longlong)local_f0 - (longlong)local_100 >> 3) * 8;
      if (0xfff < uVar1) {
        if (0x1f < (ulonglong)((longlong)local_100 + (-8 - *(longlong *)(local_100 + -2)))) {
                    /* WARNING: Subroutine does not return */
          FUN_1402a2d34(*(longlong *)(local_100 + -2),uVar1 + 0x27);
        }
      }
      FUN_140004c40();
      local_100 = (float *)0x0;
      pfStack_f8 = (float *)0x0;
      local_f0 = (float *)0x0;
    }
    GdipDeleteBrush(uVar8);
  }
  return;
}


