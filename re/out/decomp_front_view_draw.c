=== FUN_140021040 140021040

void FUN_140021040(longlong *param_1,longlong param_2,longlong param_3,longlong param_4)

{
  longlong lVar1;
  longlong lVar2;
  ulonglong uVar3;
  
  if (*param_1 != 0) {
    FUN_140020260(*param_1,param_1[1]);
    lVar1 = *param_1;
    uVar3 = param_1[2] - lVar1 & 0xfffffffffffffff0;
    lVar2 = lVar1;
    if (0xfff < uVar3) {
      lVar2 = *(longlong *)(lVar1 + -8);
      if (0x1f < (lVar1 - lVar2) - 8U) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(lVar1 - lVar2,uVar3 + 0x27);
      }
    }
    FUN_140004c40(lVar2);
  }
  *param_1 = param_2;
  param_1[1] = param_3 * 0x10 + param_2;
  param_1[2] = param_4 * 0x10 + param_2;
  return;
}


=== FUN_1400210e0 1400210e0

void FUN_1400210e0(longlong *param_1,longlong param_2,longlong param_3,longlong param_4)

{
  longlong lVar1;
  ulonglong uVar2;
  longlong lVar3;
  
  lVar3 = *param_1;
  if (lVar3 != 0) {
    lVar1 = param_1[1];
    for (; lVar3 != lVar1; lVar3 = lVar3 + 0x10) {
      FUN_1400206a0(lVar3);
    }
    lVar3 = *param_1;
    uVar2 = param_1[2] - lVar3 & 0xfffffffffffffff0;
    lVar1 = lVar3;
    if (0xfff < uVar2) {
      lVar1 = *(longlong *)(lVar3 + -8);
      if (0x1f < (lVar3 - lVar1) - 8U) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(lVar3 - lVar1,uVar2 + 0x27);
      }
    }
    FUN_140004c40(lVar1);
  }
  *param_1 = param_2;
  param_1[1] = param_3 * 0x10 + param_2;
  param_1[2] = param_4 * 0x10 + param_2;
  return;
}


=== FUN_1400211a0 1400211a0

longlong * FUN_1400211a0(longlong *param_1,ulonglong param_2)

{
  longlong *plVar1;
  longlong lVar2;
  
  plVar1 = (longlong *)FUN_140101490();
  if (plVar1 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  lVar2 = (**(code **)(*plVar1 + 0x18))(plVar1);
  *param_1 = lVar2 + 0x18;
  if (param_2 == 0) {
    lVar2 = 0;
  }
  else {
    if (param_2 < 0x10000) {
      FUN_140005890(param_1,param_2 & 0xffff);
      return param_1;
    }
    lVar2 = -1;
    do {
      lVar2 = lVar2 + 1;
    } while (*(short *)(param_2 + lVar2 * 2) != 0);
  }
  FUN_140005a10(param_1,param_2,lVar2);
  return param_1;
}


=== thunk_FUN_1400f3188 140021230

longlong thunk_FUN_1400f3188(undefined8 param_1)

{
  int iVar1;
  longlong lVar2;
  
  while( true ) {
    lVar2 = _malloc_base(param_1);
    if (lVar2 != 0) {
      return lVar2;
    }
    if (PTR_FUN_1403f0b10 == (undefined *)0x0) break;
    iVar1 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(param_1);
    if (iVar1 == 0) {
      return 0;
    }
  }
  return 0;
}


=== FUN_140021240 140021240

void FUN_140021240(longlong param_1,int *param_2,int param_3)

{
  int iVar1;
  int iVar2;
  double dVar3;
  
  *(int *)(param_1 + 0x2d4) = param_3;
  if (param_3 < 1) {
    dVar3 = DAT_140398678;
  }
  else if (param_3 == 1) {
    dVar3 = DAT_140398698;
  }
  else if (param_3 == 2) {
    dVar3 = DAT_1403986b0;
  }
  else if (param_3 == 3) {
    dVar3 = DAT_1403986c8;
  }
  else {
    dVar3 = DAT_1403986e0;
  }
  iVar2 = -0x168 - (int)(DAT_140398838 / dVar3);
  iVar1 = *param_2;
  if (*param_2 < iVar2) {
    iVar1 = iVar2;
  }
  *param_2 = iVar1;
  *(int *)(param_1 + 0x2d0) = iVar1;
  return;
}


=== FUN_1400212c0 1400212c0

ulonglong FUN_1400212c0(longlong param_1,int *param_2)

{
  int iVar1;
  int iVar2;
  ulonglong uVar3;
  uint uVar4;
  int iVar5;
  
  uVar3 = *(ulonglong *)(param_1 + 8);
  if ((uVar3 == 0) || (*(longlong *)(param_1 + 0x20) == 0)) {
    return uVar3 & 0xffffffffffffff00;
  }
  iVar1 = *(int *)(uVar3 + 0x20) + -0x80;
  iVar5 = 100;
  if (100 < iVar1) {
    iVar5 = iVar1;
  }
  iVar1 = *(int *)(uVar3 + 0x20) / 2;
  iVar2 = iVar5 / 2;
  param_2[4] = iVar1 - iVar2;
  param_2[6] = iVar2 + iVar1;
  if (*(char *)(*(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180) + 0xc) == '\0') {
    *(undefined8 *)param_2 = *(undefined8 *)(param_2 + 4);
    *(undefined8 *)(param_2 + 2) = *(undefined8 *)(param_2 + 6);
  }
  else {
    *param_2 = (iVar5 / 3 - iVar2) + iVar1;
    param_2[2] = (iVar2 - iVar5 / 3) + iVar1;
  }
  param_2[1] = 0x18;
  param_2[5] = 0x18;
  uVar4 = *(int *)(*(longlong *)(param_1 + 8) + 0x24) - 0x18;
  uVar3 = 0x28;
  if (0x28 < (int)uVar4) {
    uVar3 = (ulonglong)uVar4;
  }
  param_2[3] = (int)uVar3;
  param_2[7] = (int)uVar3;
  return CONCAT71((int7)(uVar3 >> 8),1);
}


=== FUN_1400213a0 1400213a0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined1 *
FUN_1400213a0(longlong param_1,undefined1 *param_2,undefined4 param_3,undefined4 param_4)

{
  longlong lVar1;
  char cVar2;
  int iVar3;
  int iVar4;
  uint uVar5;
  int iVar6;
  undefined1 auStack_f8 [32];
  undefined4 local_d8;
  undefined8 local_d0;
  undefined4 local_c4;
  undefined4 local_c0;
  undefined4 uStack_bc;
  undefined4 uStack_b8;
  undefined4 uStack_b4;
  undefined8 local_b0;
  undefined4 local_a8;
  undefined1 *local_98;
  int local_88;
  undefined4 uStack_84;
  int iStack_80;
  uint uStack_7c;
  int local_78;
  undefined4 uStack_74;
  int iStack_70;
  ulonglong uStack_6c;
  undefined8 uStack_64;
  undefined8 local_5c;
  undefined8 uStack_54;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_f8;
  *param_2 = 0;
  *(undefined8 *)(param_2 + 4) = 0;
  *(undefined8 *)(param_2 + 0xc) = 0;
  *(undefined8 *)(param_2 + 0x14) = 0;
  *(undefined8 *)(param_2 + 0x1c) = 0;
  *(undefined8 *)(param_2 + 0x24) = 0;
  *(undefined8 *)(param_2 + 0x2c) = 0;
  *(undefined8 *)(param_2 + 0x34) = 0;
  *(undefined8 *)(param_2 + 0x3c) = 0;
  *(undefined8 *)(param_2 + 0x44) = 0;
  *(undefined8 *)(param_2 + 0x50) = 0;
  *(undefined8 *)(param_2 + 0x58) = 0;
  local_c4 = 1;
  uStack_64 = 0;
  local_5c = 0;
  uStack_54 = 0;
  lVar1 = *(longlong *)(param_1 + 8);
  if ((lVar1 != 0) && (*(longlong *)(param_1 + 0x20) != 0)) {
    iVar3 = *(int *)(lVar1 + 0x20) + -0x80;
    iVar6 = 100;
    if (100 < iVar3) {
      iVar6 = iVar3;
    }
    iVar3 = *(int *)(lVar1 + 0x20) / 2;
    iVar4 = iVar6 / 2;
    local_78 = iVar3 - iVar4;
    iStack_70 = iVar4 + iVar3;
    if (*(char *)(*(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180) + 0xc) == '\0') {
      local_88 = local_78;
      iStack_80 = iStack_70;
    }
    else {
      iStack_80 = (iVar4 - iVar6 / 3) + iVar3;
      local_88 = (iVar6 / 3 - iVar4) + iVar3;
    }
    _uStack_84 = CONCAT44(iStack_80,0x18);
    uStack_74 = 0x18;
    uVar5 = *(int *)(lVar1 + 0x24) - 0x18;
    uStack_7c = 0x28;
    if (0x28 < (int)uVar5) {
      uStack_7c = uVar5;
    }
    uStack_6c = (ulonglong)uStack_7c;
    local_98 = param_2;
    FUN_140021560(param_1,&local_c0,param_3,param_4);
    *(undefined4 *)(param_2 + 4) = local_c0;
    *(undefined4 *)(param_2 + 8) = uStack_bc;
    *(undefined4 *)(param_2 + 0xc) = uStack_b8;
    *(undefined4 *)(param_2 + 0x10) = uStack_b4;
    *(undefined8 *)(param_2 + 0x14) = local_b0;
    *(undefined4 *)(param_2 + 0x1c) = local_a8;
    local_d8 = param_4;
    cVar2 = FUN_140023160(param_1,&local_88,param_2,param_3);
    if (cVar2 == '\0') {
      local_d0 = 0;
      local_d8 = param_4;
      FUN_140022a30(param_1,&local_88,param_2,param_3);
    }
  }
  return param_2;
}


=== FUN_140021560 140021560

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 * FUN_140021560(longlong param_1,undefined8 *param_2,int param_3,int param_4)

{
  undefined4 uVar1;
  longlong lVar2;
  longlong lVar3;
  char cVar4;
  float *pfVar5;
  int iVar6;
  float fVar7;
  float fVar8;
  double dVar9;
  double dVar10;
  undefined4 uVar11;
  undefined4 uVar12;
  undefined1 auStack_e8 [32];
  float local_c8 [2];
  undefined8 local_c0;
  undefined8 uStack_b8;
  undefined8 local_b0;
  undefined8 uStack_a8;
  undefined8 local_a0;
  undefined8 uStack_98;
  undefined8 local_90;
  undefined4 local_88;
  int local_80;
  int iStack_7c;
  int iStack_78;
  float afStack_74 [2];
  undefined4 uStack_6c;
  undefined4 local_68;
  ulonglong local_60;
  
  local_60 = DAT_1403f19c0 ^ (ulonglong)auStack_e8;
  lVar2 = *(longlong *)(param_1 + 8);
  local_90 = 0;
  local_88 = 0;
  local_c0 = 0;
  uStack_b8 = 0;
  local_b0 = 0;
  uStack_a8 = 0;
  local_a0 = 0;
  uStack_98 = 0;
  if (((lVar2 == 0) || (lVar3 = *(longlong *)(param_1 + 0x20), lVar3 == 0)) ||
     (cVar4 = FUN_1400212c0(param_1,&local_c0), cVar4 == '\0')) {
    *param_2 = 0;
    param_2[1] = 0;
    param_2[2] = 0;
    *(undefined4 *)(param_2 + 3) = 0;
  }
  else {
    uVar1 = *(undefined4 *)(lVar2 + 0x28);
    cVar4 = *(char *)(*(longlong *)(lVar3 + 0x180) + 0xc);
    iVar6 = 0x20;
    if (cVar4 == '\0') {
      iVar6 = 0x10;
    }
    uVar11 = SUB84(DAT_1403986e0,0);
    uVar12 = (undefined4)((ulonglong)DAT_1403986e0 >> 0x20);
    local_c8[0] = (float)(int)(-(uint)(cVar4 != '\0') & 0xfffffff0);
    afStack_74[0] =
         (float)((((double)param_3 - (double)(int)local_c0) /
                 ((double)(int)uStack_b8 - (double)(int)local_c0)) * DAT_1403986e0);
    pfVar5 = local_c8;
    if (local_c8[0] <= afStack_74[0]) {
      pfVar5 = afStack_74;
    }
    fVar8 = (float)iVar6 - DAT_140398620;
    if (*pfVar5 <= (float)iVar6 - DAT_140398620) {
      fVar8 = *pfVar5;
    }
    uStack_6c = uVar1;
    local_68 = uVar1;
    fVar7 = floorf(fVar8);
    local_80 = (int)fVar7;
    iStack_7c = local_80;
    fVar8 = ceilf(fVar8);
    iStack_78 = (int)fVar8;
    iVar6 = *(int *)(param_1 + 0x2d4);
    dVar9 = ((double)param_4 - (double)uStack_b8._4_4_) /
            ((double)local_c0._4_4_ - (double)uStack_b8._4_4_);
    if (iVar6 < 2) {
      dVar10 = DAT_1403986d0;
      if (iVar6 < 1) {
        uVar11 = SUB84(DAT_140398678,0);
        uVar12 = (int)((ulonglong)DAT_140398678 >> 0x20);
      }
      else {
        uVar11 = (undefined4)DAT_140398698;
        uVar12 = (undefined4)((ulonglong)DAT_140398698 >> 0x20);
      }
    }
    else {
      dVar10 = DAT_140398678;
      if ((iVar6 < 3) && (dVar10 = DAT_1403986b8, iVar6 == 2)) {
        uVar11 = (undefined4)DAT_1403986b0;
        uVar12 = (undefined4)((ulonglong)DAT_1403986b0 >> 0x20);
      }
      else if (iVar6 == 3) {
        uVar11 = (undefined4)DAT_1403986c8;
        uVar12 = (undefined4)((ulonglong)DAT_1403986c8 >> 0x20);
      }
    }
    dVar9 = (double)FUN_1402a8ee4((DAT_140398718 / (double)CONCAT44(uVar12,uVar11) -
                                  (double)*(int *)(param_1 + 0x2d0)) * dVar9 +
                                  (DAT_140398678 - dVar9) * (double)-*(int *)(param_1 + 0x2d0));
    iVar6 = (int)dVar9;
    if (iVar6 < 0) {
      iVar6 = 0;
    }
    if (0x168 < iVar6) {
      iVar6 = 0x168;
    }
    *param_2 = CONCAT44(iStack_7c,local_80);
    param_2[1] = CONCAT44(afStack_74[0],iStack_78);
    param_2[2] = CONCAT44(uStack_6c,(int)((double)(int)((double)iVar6 / dVar10) * dVar10));
    *(undefined4 *)(param_2 + 3) = uVar1;
  }
  return param_2;
}


=== FUN_140021800 140021800

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140021800(longlong param_1,longlong param_2)

{
  int iVar1;
  ulonglong uVar2;
  ulonglong uVar3;
  ulonglong uVar4;
  ulonglong uVar5;
  undefined4 uVar6;
  double dVar7;
  double dVar8;
  double dVar9;
  double dVar10;
  double dVar11;
  undefined8 uVar12;
  undefined8 uVar13;
  undefined8 uVar14;
  ulonglong uVar15;
  undefined8 *puVar16;
  longlong *plVar17;
  longlong lVar18;
  int *piVar19;
  undefined8 uVar20;
  uint uVar21;
  int iVar22;
  float fVar23;
  double dVar24;
  double dVar25;
  double dVar26;
  undefined4 uVar27;
  undefined4 uVar28;
  undefined4 uVar29;
  undefined4 uVar30;
  undefined4 uVar31;
  undefined4 uVar32;
  undefined4 uVar33;
  undefined4 uVar34;
  undefined1 auStack_178 [32];
  ulonglong local_158;
  undefined8 local_150;
  uint local_148;
  int *local_140;
  ulonglong local_138;
  undefined1 local_130 [8];
  undefined8 *local_128;
  undefined1 local_120 [16];
  undefined8 local_110;
  short local_108 [16];
  ulonglong local_e8;
  
  local_e8 = DAT_1403f19c0 ^ (ulonglong)auStack_178;
  local_148 = 0;
  iVar22 = 0x10;
  local_140 = (int *)(param_2 + 0x18);
  local_110 = (longlong *)(param_2 + 0x10);
  if (*(char *)(*(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180) + 0xc) == '\0') {
    local_140 = (int *)(param_2 + 0x18);
    local_110 = (longlong *)(param_2 + 0x10);
  }
  else {
    iVar22 = 0x30;
    FUN_140106a78(*(undefined8 *)(param_1 + 0xe0));
    FUN_140106ed8(*(undefined8 *)(param_1 + 0xe0));
    uVar20 = *(undefined8 *)(param_1 + 0x28);
    uVar13 = *(undefined8 *)(param_1 + 0xe0);
    local_158._0_4_ = (float)*(int *)(param_2 + 0xc);
    uVar12 = FUN_140105084(local_120);
    FUN_14010696c(uVar20,uVar12,uVar13);
    uVar20 = *(undefined8 *)(param_1 + 0x28);
    uVar13 = *(undefined8 *)(param_1 + 0xe0);
    local_158 = CONCAT44(local_158._4_4_,(float)*(int *)(param_2 + 0xc));
    uVar12 = FUN_140105084(local_120);
    FUN_14010696c(uVar20,uVar12,uVar13);
    FUN_140106ed8(*(undefined8 *)(param_1 + 0xe0));
  }
  dVar7 = DAT_140398678;
  uVar6 = DAT_140398620;
  uVar21 = 0;
  uVar27 = SUB84(DAT_140398678,0);
  uVar28 = (undefined4)((ulonglong)DAT_140398678 >> 0x20);
  plVar17 = (longlong *)(param_2 + 0x10);
  piVar19 = (int *)(param_2 + 0x18);
  do {
    FUN_1402a8ee4((dVar7 - (double)((float)(int)uVar21 / (float)iVar22)) * (double)(int)*plVar17 +
                  (double)*piVar19 * (double)((float)(int)uVar21 / (float)iVar22));
    local_138 = *(ulonglong *)(param_1 + 0x28);
    if ((uVar21 & 1) == 0) {
      uVar20 = *(undefined8 *)(param_1 + 0xe8);
    }
    else {
      uVar20 = *(undefined8 *)(param_1 + 0xf0);
    }
    uVar13 = FUN_140105020(&local_128);
    uVar12 = FUN_140105020(local_130);
    local_150 = 0;
    local_158 = CONCAT44(local_158._4_4_,uVar6);
    FUN_140106710(local_138,uVar12,uVar13,uVar20);
    dVar24 = DAT_140398718;
    dVar11 = DAT_1403986e0;
    dVar10 = DAT_1403986c8;
    dVar9 = DAT_1403986b0;
    dVar8 = DAT_140398698;
    uVar21 = uVar21 + 1;
    plVar17 = local_110;
    piVar19 = local_140;
  } while ((int)uVar21 <= iVar22);
  if (*(int *)(param_1 + 0x2d4) < 2) {
    uVar31 = SUB84(DAT_1403986d0,0);
    uVar32 = (int)((ulonglong)DAT_1403986d0 >> 0x20);
  }
  else if (*(int *)(param_1 + 0x2d4) < 3) {
    uVar31 = (int)DAT_1403986b8;
    uVar32 = (int)((ulonglong)DAT_1403986b8 >> 0x20);
  }
  else {
    uVar31 = uVar27;
    uVar32 = uVar28;
  }
  iVar22 = 0;
  fVar23 = 0.0;
  uVar30 = SUB84(DAT_1403986b0,0);
  uVar2 = (ulonglong)DAT_1403986b0 >> 0x20;
  dVar26 = (double)CONCAT44(uVar32,uVar31) * DAT_1403986b0;
  uVar29 = SUB84(DAT_140398698,0);
  uVar3 = (ulonglong)DAT_140398698 >> 0x20;
  uVar33 = SUB84(DAT_1403986c8,0);
  uVar4 = (ulonglong)DAT_1403986c8 >> 0x20;
  uVar34 = SUB84(DAT_1403986e0,0);
  uVar5 = (ulonglong)DAT_1403986e0 >> 0x20;
  do {
    iVar1 = *(int *)(param_1 + 0x2d4);
    if (iVar1 < 1) {
      dVar25 = dVar7;
    }
    else if (iVar1 == 1) {
      dVar25 = dVar8;
    }
    else if (iVar1 == 2) {
      dVar25 = dVar9;
    }
    else if (iVar1 == 3) {
      dVar25 = dVar10;
    }
    else {
      dVar25 = dVar11;
    }
    dVar25 = ((double)((float)*(int *)(param_1 + 0x2d0) + fVar23) * dVar25) / dVar24;
    dVar25 = (double)FUN_1402a8ee4((dVar7 - dVar25) * (double)*(int *)(param_2 + 0xc) +
                                   (double)*(int *)(param_2 + 4) * dVar25);
    if (((*(int *)(param_2 + 4) <= (int)dVar25) && ((int)dVar25 <= *(int *)(param_2 + 0xc))) &&
       (0 < iVar22)) {
      uVar20 = *(undefined8 *)(param_1 + 0x28);
      if (iVar22 == 0x50) {
        uVar13 = *(undefined8 *)(param_1 + 0xe8);
      }
      else {
        uVar13 = *(undefined8 *)(param_1 + 0xf0);
      }
      uVar12 = FUN_140105020(local_130);
      uVar14 = FUN_140105020(&local_128);
      local_150 = 0;
      local_158 = CONCAT44(local_158._4_4_,uVar6);
      FUN_140106710(uVar20,uVar14,uVar12,uVar13);
    }
    iVar22 = (int)((double)iVar22 + dVar26);
    fVar23 = (float)iVar22;
  } while (fVar23 <= DAT_1403987f0);
  iVar22 = 0;
  local_138 = local_138 & 0xffffffff00000000;
  fVar23 = 0.0;
  do {
    iVar1 = *(int *)(param_1 + 0x2d4);
    if (iVar1 < 1) {
      dVar26 = dVar7;
    }
    else if (iVar1 == 1) {
      dVar26 = dVar8;
    }
    else if (iVar1 == 2) {
      dVar26 = dVar9;
    }
    else if (iVar1 == 3) {
      dVar26 = dVar10;
    }
    else {
      dVar26 = dVar11;
    }
    dVar26 = ((double)((float)*(int *)(param_1 + 0x2d0) + fVar23) * dVar26) / dVar24;
    dVar26 = (double)FUN_1402a8ee4((dVar7 - dVar26) * (double)*(int *)(param_2 + 0xc) +
                                   (double)*(int *)(param_2 + 4) * dVar26);
    if ((*(int *)(param_2 + 4) <= (int)dVar26) && ((int)dVar26 <= *(int *)(param_2 + 0xc))) {
      FUN_140004260(local_108,0x10,L"%.1f",(double)iVar22 / DAT_1403986d0);
      uVar15 = FUN_140105020(local_130);
      uVar20 = *(undefined8 *)(param_1 + 200);
      puVar16 = (undefined8 *)FUN_1400f3188(0x20);
      local_128 = puVar16;
      if (puVar16 == (undefined8 *)0x0) {
        plVar17 = (longlong *)0x0;
      }
      else {
        *puVar16 = 0;
        puVar16[1] = 0;
        puVar16[2] = 0;
        puVar16[3] = 0;
        plVar17 = (longlong *)FUN_140101490();
        if (plVar17 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
          FUN_140005e10(0x80004005);
        }
        lVar18 = (**(code **)(*plVar17 + 0x18))(plVar17);
        local_140 = (int *)(lVar18 + 0x18);
        if (local_108 < (short *)0x10000) {
          FUN_140005890(&local_140,(ulonglong)local_108 & 0xffff);
        }
        else {
          lVar18 = -1;
          do {
            lVar18 = lVar18 + 1;
          } while (local_108[lVar18] != 0);
          FUN_140005a10(&local_140,local_108);
        }
        uVar21 = local_148 | 1;
        local_110 = (longlong *)(CONCAT44(local_110._4_4_,local_148) | 1);
        local_150 = CONCAT44(local_150._4_4_,1);
        local_158 = uVar15;
        plVar17 = (longlong *)
                  FUN_14010530c(puVar16,*(undefined8 *)(param_1 + 0x28),&local_140,uVar20);
        local_148 = uVar21;
      }
      uVar21 = local_148 | 2;
      local_110 = plVar17;
      if ((local_148 & 1) != 0) {
        local_148 = local_148 & 0xfffffffe | 2;
        LOCK();
        piVar19 = local_140 + -2;
        iVar22 = *piVar19;
        *piVar19 = *piVar19 + -1;
        UNLOCK();
        uVar21 = local_148;
        if (iVar22 < 2) {
          (**(code **)(**(longlong **)(local_140 + -6) + 8))();
          uVar21 = local_148;
        }
      }
      local_148 = uVar21;
      (**(code **)(*(longlong *)plVar17[3] + 0x18))((longlong *)plVar17[3],1);
      uVar20 = *(undefined8 *)(param_1 + 0x28);
      uVar13 = *(undefined8 *)(param_1 + 0x1a8);
      uVar12 = FUN_140105020(local_120);
      local_158 = local_158 & 0xffffffff00000000;
      FUN_14010686c(uVar20,uVar12,plVar17,uVar13);
      (**(code **)(*plVar17 + 8))(plVar17,1);
      iVar22 = (int)local_138;
    }
    iVar22 = (int)((double)iVar22 + (double)CONCAT44(uVar32,uVar31) * dVar9);
    local_138 = CONCAT44(local_138._4_4_,iVar22);
    fVar23 = (float)iVar22;
  } while (fVar23 <= DAT_1403987f0);
  iVar22 = *(int *)(param_1 + 0x2d4);
  if (iVar22 < 1) {
    uVar29 = uVar27;
  }
  else {
    uVar28 = (int)uVar3;
    if (iVar22 != 1) {
      if (iVar22 == 2) {
        uVar29 = uVar30;
        uVar28 = (int)uVar2;
      }
      else if (iVar22 == 3) {
        uVar29 = uVar33;
        uVar28 = (int)uVar4;
      }
      else {
        uVar29 = uVar34;
        uVar28 = (int)uVar5;
      }
    }
  }
  dVar24 = ((double)((float)*(int *)(param_1 + 0x2d0) + 0.0) * (double)CONCAT44(uVar28,uVar29)) /
           dVar24;
  FUN_1402a8ee4((double)*(int *)(param_2 + 0xc) * (dVar7 - dVar24) +
                (double)*(int *)(param_2 + 4) * dVar24);
  uVar20 = *(undefined8 *)(param_1 + 0x28);
  uVar13 = *(undefined8 *)(param_1 + 0xf8);
  uVar12 = FUN_140105020(local_120);
  uVar14 = FUN_140105020(local_130);
  local_150 = 0;
  local_158 = CONCAT44(local_158._4_4_,uVar6);
  FUN_140106710(uVar20,uVar14,uVar12,uVar13);
  return;
}


=== FUN_140021fe0 140021fe0

void FUN_140021fe0(longlong param_1,undefined8 param_2,undefined8 *param_3)

{
  int iVar1;
  int iVar2;
  longlong *plVar3;
  longlong lVar4;
  longlong *plVar5;
  longlong *plVar6;
  longlong *plVar7;
  
  if (param_3 == (undefined8 *)0x0) {
    param_3 = (undefined8 *)(*(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180) + 0x328);
  }
  plVar3 = (longlong *)param_3[1];
  for (plVar7 = (longlong *)*param_3; plVar7 != plVar3; plVar7 = plVar7 + 2) {
    lVar4 = *plVar7;
    if ((*(int *)(lVar4 + 0x24) != 9) || (*(int *)(lVar4 + 0x28) != 1)) {
      FUN_140021fe0(param_1,param_2,lVar4 + 0x58);
    }
    lVar4 = *plVar7;
    if ((*(int *)(lVar4 + 0x24) == 9) && (*(int *)(lVar4 + 0x28) == 1)) {
      iVar1 = *(int *)(lVar4 + 0x4c);
      iVar2 = *(int *)(*(longlong *)(param_1 + 8) + 0x28);
      if ((iVar1 < iVar2 + 0x3c) &&
         (iVar2 + -0x3c < *(int *)(*(longlong *)(*(longlong *)(lVar4 + 0x60) + -0x10) + 0x4c))) {
        if ((((*(int *)(lVar4 + 0x50) == **(int **)(*(longlong *)(param_1 + 8) + 0x130)) ==
              (bool)*(char *)(param_1 + 0x2c8)) && (iVar1 + -0x3c < iVar2)) &&
           (iVar2 < iVar1 + 0x3c)) {
          FUN_1400223c0(param_1,param_2);
        }
        plVar5 = *(longlong **)(*plVar7 + 0x60);
        for (plVar6 = *(longlong **)(*plVar7 + 0x58); plVar6 != plVar5; plVar6 = plVar6 + 2) {
          if ((*(int *)(*plVar6 + 0x50) == **(int **)(*(longlong *)(param_1 + 8) + 0x130)) ==
              (bool)*(char *)(param_1 + 0x2c8)) {
            iVar1 = *(int *)(*plVar6 + 0x4c);
            iVar2 = *(int *)(*(longlong *)(param_1 + 8) + 0x28);
            if ((iVar1 + -0x3c < iVar2) && (iVar2 < iVar1 + 0x3c)) {
              FUN_1400223c0(param_1,param_2);
            }
          }
        }
      }
    }
  }
  return;
}


=== FUN_140022160 140022160

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140022160(longlong param_1,undefined8 param_2)

{
  int *piVar1;
  int iVar2;
  longlong lVar3;
  longlong *plVar4;
  longlong *plVar5;
  longlong *plVar6;
  float fVar7;
  longlong *plVar8;
  longlong *plVar9;
  undefined1 auStack_a8 [32];
  float local_88;
  float local_80;
  undefined1 local_78 [16];
  undefined8 local_68;
  longlong local_60;
  longlong *plStack_58;
  ulonglong local_50;
  
  fVar7 = DAT_14039860c;
  local_50 = DAT_1403f19c0 ^ (ulonglong)auStack_a8;
  lVar3 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180);
  plVar4 = *(longlong **)(lVar3 + 0x330);
  for (plVar9 = *(longlong **)(lVar3 + 0x328); plVar9 != plVar4; plVar9 = plVar9 + 2) {
    lVar3 = *plVar9;
    if ((((*(int *)(lVar3 + 0x24) == 10) && (*(int *)(lVar3 + 0x28) == 1)) &&
        (iVar2 = *(int *)(*(longlong *)(param_1 + 8) + 0x28), *(int *)(lVar3 + 0x4c) < iVar2 + 0x3c)
        ) && (iVar2 + -0x3c < *(int *)(*(longlong *)(*(longlong *)(lVar3 + 0x60) + -0x10) + 0x4c)))
    {
      local_78 = ZEXT816(0);
      local_68 = 0;
      if (plVar9[1] != 0) {
        LOCK();
        piVar1 = (int *)(plVar9[1] + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      local_60 = *plVar9;
      plVar5 = (longlong *)plVar9[1];
      plStack_58 = plVar5;
      if ((*(int *)(local_60 + 0x50) == **(int **)(*(longlong *)(param_1 + 8) + 0x130)) ==
          (bool)*(char *)(param_1 + 0x2c8)) {
        iVar2 = *(int *)(*(longlong *)(param_1 + 8) + 0x28);
        if ((*(int *)(local_60 + 0x4c) + -0x3c < iVar2) &&
           (iVar2 < *(int *)(local_60 + 0x4c) + 0x3c)) {
          local_80 = (float)*(int *)(local_60 + 0x40);
          local_88 = (float)*(int *)(local_60 + 0x3c);
          FUN_1400226f0(param_1,param_2,local_60,(float)*(int *)(local_60 + 0x38) + local_88 * fVar7
                       );
        }
      }
      plVar6 = *(longlong **)(*plVar9 + 0x60);
      for (plVar8 = *(longlong **)(*plVar9 + 0x58); plVar8 != plVar6; plVar8 = plVar8 + 2) {
        lVar3 = *plVar8;
        if ((*(int *)(lVar3 + 0x50) == **(int **)(*(longlong *)(param_1 + 8) + 0x130)) ==
            (bool)*(char *)(param_1 + 0x2c8)) {
          iVar2 = *(int *)(*(longlong *)(param_1 + 8) + 0x28);
          if ((*(int *)(lVar3 + 0x4c) + -0x3c < iVar2) && (iVar2 < *(int *)(lVar3 + 0x4c) + 0x3c)) {
            local_80 = (float)*(int *)(lVar3 + 0x40);
            local_88 = (float)*(int *)(lVar3 + 0x3c);
            FUN_1400226f0(param_1,param_2,lVar3,(float)*(int *)(lVar3 + 0x38) + local_88 * fVar7);
          }
        }
      }
      if (plVar5 != (longlong *)0x0) {
        LOCK();
        plVar6 = plVar5 + 1;
        lVar3 = *plVar6;
        *(int *)plVar6 = (int)*plVar6 + -1;
        UNLOCK();
        if ((int)lVar3 == 1) {
          (**(code **)*plVar5)(plVar5);
          LOCK();
          piVar1 = (int *)((longlong)plVar5 + 0xc);
          iVar2 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar2 == 1) {
            (**(code **)(*plVar5 + 8))(plVar5);
          }
        }
      }
      FUN_1400201d0(local_78);
    }
  }
  return;
}


=== FUN_1400223c0 1400223c0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400223c0(longlong param_1,int *param_2,longlong param_3)

{
  undefined8 uVar1;
  undefined8 uVar2;
  float fVar3;
  int iVar4;
  double dVar5;
  double dVar6;
  double dVar7;
  float fVar8;
  undefined1 auStack_b8 [32];
  undefined8 local_98;
  undefined1 local_88 [16];
  float local_78;
  float local_74;
  float local_70;
  float local_6c;
  ulonglong local_68;
  
  dVar5 = DAT_140398678;
  local_68 = DAT_1403f19c0 ^ (ulonglong)auStack_b8;
  if (((**(char **)(*(longlong *)(param_1 + 8) + 0x128) != '\0') &&
      (*(char *)(*(longlong *)(param_1 + 8) + 0x30) == '\0')) || (1 < *(int *)(param_3 + 0x28) - 3U)
     ) {
    iVar4 = *(int *)(param_1 + 0x2d4);
    if (iVar4 < 1) {
      dVar6 = DAT_140398678;
    }
    else if (iVar4 == 1) {
      dVar6 = DAT_140398698;
    }
    else if (iVar4 == 2) {
      dVar6 = DAT_1403986b0;
    }
    else if (iVar4 == 3) {
      dVar6 = DAT_1403986c8;
    }
    else {
      dVar6 = DAT_1403986e0;
    }
    dVar6 = ((double)((float)*(int *)(param_1 + 0x2d0) + (float)*(int *)(param_3 + 0x40)) * dVar6) /
            DAT_140398718;
    dVar6 = (double)FUN_1402a8ee4((DAT_140398678 - dVar6) * (double)param_2[3] +
                                  (double)param_2[1] * dVar6);
    iVar4 = (int)dVar6;
    if ((param_2[1] <= iVar4) && (iVar4 <= param_2[3])) {
      dVar6 = (double)((float)(*(int *)(param_3 + 0x3c) + *(int *)(param_3 + 0x38)) * DAT_1403985ec)
      ;
      dVar6 = (double)FUN_1402a8ee4((dVar5 - dVar6) * (double)*param_2 + (double)param_2[2] * dVar6)
      ;
      fVar3 = DAT_140398620;
      dVar7 = (double)((float)*(int *)(param_3 + 0x38) * DAT_1403985ec);
      fVar8 = (float)(int)dVar6 - DAT_140398620;
      dVar5 = (double)FUN_1402a8ee4((dVar5 - dVar7) * (double)*param_2 + (double)param_2[2] * dVar7)
      ;
      local_74 = (float)iVar4 - DAT_140398690;
      local_6c = (float)iVar4 + DAT_140398690;
      local_78 = (float)(int)dVar5 + fVar3;
      local_70 = fVar8;
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x1c0));
      FUN_140106ed8(*(undefined8 *)(param_1 + 0xd8));
      if (((*(int *)(param_3 + 0x24) == 8) || (*(int *)(param_3 + 0x24) == 9)) &&
         ((*(int *)(param_3 + 0x28) == 2 || (*(int *)(param_3 + 0x28) == 5)))) {
        uVar1 = *(undefined8 *)(param_1 + 0x28);
        uVar2 = *(undefined8 *)(param_1 + 0x1c0);
        FUN_140105030(local_88,&local_78);
        FUN_14010696c(uVar1,local_88,uVar2);
      }
      uVar1 = *(undefined8 *)(param_1 + 0x28);
      uVar2 = *(undefined8 *)(param_1 + 0xd8);
      FUN_140105030(local_88,&local_78);
      local_98 = 0;
      FUN_14010678c(uVar1,local_88,uVar2,fVar3);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x1c0));
      FUN_140106ed8(*(undefined8 *)(param_1 + 0xd8));
    }
  }
  return;
}


=== FUN_1400226f0 1400226f0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400226f0(longlong param_1,int *param_2,longlong param_3,float param_4,float param_5,
                  float param_6)

{
  undefined8 uVar1;
  undefined8 uVar2;
  float fVar3;
  int iVar4;
  double dVar5;
  double dVar6;
  double dVar7;
  float fVar8;
  undefined1 auStack_e8 [32];
  undefined8 local_c8;
  undefined1 local_b8 [16];
  float local_a8;
  float local_a4;
  float local_a0;
  float local_9c;
  ulonglong local_98;
  
  dVar5 = DAT_140398678;
  local_98 = DAT_1403f19c0 ^ (ulonglong)auStack_e8;
  if (((**(char **)(*(longlong *)(param_1 + 8) + 0x128) != '\0') &&
      (*(char *)(*(longlong *)(param_1 + 8) + 0x30) == '\0')) || (1 < *(int *)(param_3 + 0x28) - 3U)
     ) {
    iVar4 = *(int *)(param_1 + 0x2d4);
    if (iVar4 < 1) {
      dVar6 = DAT_140398678;
    }
    else if (iVar4 == 1) {
      dVar6 = DAT_140398698;
    }
    else if (iVar4 == 2) {
      dVar6 = DAT_1403986b0;
    }
    else if (iVar4 == 3) {
      dVar6 = DAT_1403986c8;
    }
    else {
      dVar6 = DAT_1403986e0;
    }
    dVar6 = ((double)((float)*(int *)(param_1 + 0x2d0) + param_6) * dVar6) / DAT_140398718;
    dVar6 = (double)FUN_1402a8ee4((DAT_140398678 - dVar6) * (double)param_2[3] +
                                  (double)param_2[1] * dVar6);
    iVar4 = (int)dVar6;
    if ((param_2[1] <= iVar4) && (iVar4 <= param_2[3])) {
      param_5 = param_5 * DAT_14039860c;
      dVar6 = (double)((param_5 + param_4) * DAT_1403985ec);
      dVar6 = (double)FUN_1402a8ee4((dVar5 - dVar6) * (double)*param_2 + (double)param_2[2] * dVar6)
      ;
      fVar3 = DAT_140398620;
      dVar7 = (double)((param_4 - param_5) * DAT_1403985ec);
      fVar8 = (float)(int)dVar6 - DAT_140398620;
      dVar5 = (double)FUN_1402a8ee4((dVar5 - dVar7) * (double)*param_2 + (double)param_2[2] * dVar7)
      ;
      local_a4 = (float)iVar4 - DAT_140398690;
      local_9c = (float)iVar4 + DAT_140398690;
      local_a8 = (float)(int)dVar5 + fVar3;
      local_a0 = fVar8;
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x1c8));
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x1d8));
      FUN_140106ed8(*(undefined8 *)(param_1 + 0xd8));
      uVar1 = *(undefined8 *)(param_1 + 0x28);
      uVar2 = *(undefined8 *)(param_1 + 0xd8);
      FUN_140105030(local_b8,&local_a8);
      local_c8 = 0;
      FUN_14010678c(uVar1,local_b8,uVar2,fVar3);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x1c8));
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x1d8));
      FUN_140106ed8(*(undefined8 *)(param_1 + 0xd8));
    }
  }
  return;
}


