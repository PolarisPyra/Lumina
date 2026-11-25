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


=== FUN_140010d80 140010d80

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140010d80(longlong param_1)

{
  longlong *plVar1;
  longlong *plVar2;
  char cVar3;
  longlong *plVar4;
  undefined8 *puVar5;
  undefined8 *puVar6;
  longlong lVar7;
  longlong *plVar8;
  longlong lVar9;
  longlong *plVar10;
  undefined8 *puVar11;
  longlong lVar12;
  undefined4 uVar13;
  undefined1 auStack_e8 [32];
  undefined4 local_c8;
  longlong *local_b8;
  longlong *local_b0;
  undefined8 local_a8;
  undefined8 uStack_a0;
  longlong local_98;
  undefined8 *local_88;
  undefined1 local_80 [24];
  longlong local_68;
  undefined1 local_60 [24];
  longlong local_48;
  undefined4 uStack_40;
  undefined4 uStack_3c;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_e8;
  plVar1 = (longlong *)(param_1 + 0x30);
  plVar4 = *(longlong **)*plVar1;
  cVar3 = *(char *)((longlong)plVar4 + 0x19);
  while (cVar3 == '\0') {
    *(undefined4 *)(plVar4 + 9) = 0;
    plVar10 = (longlong *)plVar4[2];
    if (*(char *)((longlong)plVar10 + 0x19) == '\0') {
      cVar3 = *(char *)(*plVar10 + 0x19);
      plVar4 = plVar10;
      plVar10 = (longlong *)*plVar10;
      while (cVar3 == '\0') {
        cVar3 = *(char *)(*plVar10 + 0x19);
        plVar4 = plVar10;
        plVar10 = (longlong *)*plVar10;
      }
    }
    else {
      cVar3 = *(char *)(plVar4[1] + 0x19);
      plVar8 = (longlong *)plVar4[1];
      plVar10 = plVar4;
      while ((plVar4 = plVar8, cVar3 == '\0' && (plVar10 == (longlong *)plVar4[2]))) {
        cVar3 = *(char *)(plVar4[1] + 0x19);
        plVar8 = (longlong *)plVar4[1];
        plVar10 = plVar4;
      }
    }
    cVar3 = *(char *)((longlong)plVar4 + 0x19);
  }
  lVar9 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180);
  plVar4 = *(longlong **)(lVar9 + 0x3b8);
  plVar10 = *(longlong **)(lVar9 + 0x3c0);
  do {
    if (plVar4 == plVar10) {
      plVar4 = *(longlong **)*plVar1;
      if (plVar4 != (longlong *)*plVar1) {
        do {
          if ((int)plVar4[9] == 0) {
            plVar10 = (longlong *)plVar4[8];
            if (plVar10 != (longlong *)0x0) {
              (**(code **)(*plVar10 + 8))(plVar10,1);
            }
            plVar10 = (longlong *)plVar4[2];
            if (*(char *)((longlong)plVar10 + 0x19) == '\0') {
              cVar3 = *(char *)(*plVar10 + 0x19);
              plVar8 = (longlong *)*plVar10;
              while (cVar3 == '\0') {
                cVar3 = *(char *)(*plVar8 + 0x19);
                plVar10 = plVar8;
                plVar8 = (longlong *)*plVar8;
              }
            }
            else {
              cVar3 = *(char *)(plVar4[1] + 0x19);
              plVar2 = (longlong *)plVar4[1];
              plVar8 = plVar4;
              while ((plVar10 = plVar2, cVar3 == '\0' && (plVar8 == (longlong *)plVar10[2]))) {
                cVar3 = *(char *)(plVar10[1] + 0x19);
                plVar2 = (longlong *)plVar10[1];
                plVar8 = plVar10;
              }
            }
            lVar9 = FUN_140008120(plVar1,plVar4);
            FUN_140002a40(lVar9 + 0x20);
            FUN_140004c40(lVar9,0x50);
          }
          else {
            plVar10 = (longlong *)plVar4[2];
            if (*(char *)((longlong)plVar10 + 0x19) == '\0') {
              cVar3 = *(char *)(*plVar10 + 0x19);
              plVar4 = (longlong *)*plVar10;
              while (cVar3 == '\0') {
                cVar3 = *(char *)(*plVar4 + 0x19);
                plVar10 = plVar4;
                plVar4 = (longlong *)*plVar4;
              }
            }
            else {
              cVar3 = *(char *)(plVar4[1] + 0x19);
              plVar8 = (longlong *)plVar4[1];
              while ((plVar10 = plVar8, cVar3 == '\0' && (plVar4 == (longlong *)plVar10[2]))) {
                cVar3 = *(char *)(plVar10[1] + 0x19);
                plVar8 = (longlong *)plVar10[1];
                plVar4 = plVar10;
              }
            }
          }
          plVar4 = plVar10;
        } while (plVar10 != (longlong *)*plVar1);
      }
      return;
    }
    lVar7 = 0;
    lVar9 = *plVar4;
    uVar13 = FUN_140020570(plVar1,&local_a8,lVar9 + 0x28);
    if (*(char *)(local_98 + 0x19) == '\0') {
      lVar12 = local_98;
      cVar3 = FUN_140020710(uVar13,lVar9 + 0x28,local_98 + 0x20);
      if ((cVar3 != '\0') || (lVar12 == *plVar1)) goto LAB_140010e90;
      *(int *)(lVar12 + 0x48) = *(int *)(lVar12 + 0x48) + 1;
    }
    else {
LAB_140010e90:
      puVar5 = (undefined8 *)FUN_1400f3188(0x50);
      local_88 = puVar5;
      if (puVar5 != (undefined8 *)0x0) {
        *puVar5 = 0;
        puVar5[1] = 0;
        puVar5[2] = 0;
        puVar5[3] = 0;
        puVar5[4] = 0;
        puVar5[5] = 0;
        puVar5[6] = 0;
        puVar5[7] = 0;
        puVar5[8] = 0;
        puVar5[9] = 0;
        puVar6 = (undefined8 *)FUN_140105124(local_80,0,0);
        puVar11 = (undefined8 *)(*plVar4 + 0x28);
        if (7 < *(ulonglong *)(*plVar4 + 0x40)) {
          puVar11 = (undefined8 *)*puVar11;
        }
        local_c8 = 1;
        lVar7 = FUN_140104d84(puVar5,*(undefined8 *)(param_1 + 0x28),puVar11,*puVar6);
      }
      uStack_40 = 1;
      lVar9 = *plVar4 + 0x28;
      local_48 = lVar7;
      puVar5 = (undefined8 *)FUN_140020570(plVar1,local_60,lVar9);
      local_a8 = *puVar5;
      uStack_a0 = puVar5[1];
      local_68 = puVar5[2];
      if ((*(char *)(local_68 + 0x19) != '\0') ||
         (cVar3 = FUN_140020710((int)local_68,lVar9,local_68 + 0x20), cVar3 != '\0')) {
        if (*(longlong *)(param_1 + 0x38) == 0x333333333333333) {
                    /* WARNING: Subroutine does not return */
          FUN_140008790();
        }
        lVar7 = *plVar1;
        local_b0 = (longlong *)0x0;
        local_b8 = plVar1;
        plVar8 = (longlong *)FUN_1400f3188(0x50);
        local_b0 = plVar8;
        FUN_1400034a0(plVar8 + 4,lVar9);
        plVar8[8] = local_48;
        plVar8[9] = CONCAT44(uStack_3c,uStack_40);
        *plVar8 = lVar7;
        plVar8[1] = lVar7;
        plVar8[2] = lVar7;
        *(undefined2 *)(plVar8 + 3) = 0;
        local_b0 = (longlong *)0x0;
        FUN_140007ce0(plVar1,&local_a8,plVar8);
      }
    }
    plVar4 = plVar4 + 2;
  } while( true );
}


=== FUN_140011130 140011130

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140011130(longlong param_1,longlong param_2)

{
  int *piVar1;
  longlong lVar2;
  longlong lVar3;
  float fVar4;
  double dVar5;
  char cVar6;
  float extraout_EAX;
  undefined8 uVar7;
  undefined8 uVar8;
  undefined8 uVar9;
  uint extraout_var;
  undefined8 *puVar10;
  longlong *plVar11;
  ulonglong uVar12;
  longlong lVar13;
  undefined8 ***pppuVar14;
  longlong *plVar15;
  ulonglong uVar16;
  uint uVar17;
  int iVar18;
  ulonglong uVar19;
  ulonglong uVar20;
  longlong lVar21;
  uint uVar22;
  int iVar23;
  float fVar24;
  undefined8 uVar25;
  double dVar26;
  double dVar27;
  float fVar28;
  undefined1 auStack_2b8 [32];
  undefined8 local_298;
  undefined8 local_290;
  char local_288;
  char local_287;
  char local_286;
  uint local_284;
  int local_280;
  uint local_27c;
  int local_278;
  ulonglong local_270;
  int local_268;
  int local_264;
  int local_260;
  ulonglong local_258;
  longlong local_250;
  longlong local_248;
  longlong *local_240;
  int local_238;
  uint local_234;
  longlong local_230;
  longlong local_228;
  undefined1 local_220 [8];
  undefined1 local_218 [16];
  undefined8 ***local_208 [3];
  ulonglong local_1f0;
  undefined8 ***local_1e8 [3];
  ulonglong local_1d0;
  undefined8 *local_1c8;
  undefined1 local_1b8 [8];
  undefined8 *local_1b0;
  undefined1 local_1a8 [8];
  undefined1 local_1a0 [16];
  undefined1 local_190 [8];
  undefined1 local_188 [16];
  longlong local_178;
  undefined1 local_170 [8];
  undefined1 local_168 [8];
  undefined8 local_160;
  undefined8 uStack_158;
  undefined8 local_150;
  undefined8 uStack_148;
  undefined1 local_140 [32];
  undefined1 local_120 [32];
  undefined1 local_100 [16];
  undefined1 local_f0 [16];
  undefined1 local_e0 [16];
  undefined8 local_d0;
  longlong *local_c8;
  ulonglong local_c0;
  
  dVar5 = DAT_140398678;
  local_c0 = DAT_1403f19c0 ^ (ulonglong)auStack_2b8;
  local_284 = 0;
  local_d0 = (longlong *)((ulonglong)local_d0 & 0xffffffff00000000);
  lVar13 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180);
  plVar11 = *(longlong **)(lVar13 + 0x3c0);
  plVar15 = *(longlong **)(lVar13 + 0x3b8);
  if (plVar15 != plVar11) {
    do {
      lVar13 = *plVar15;
      uVar25 = FUN_140020570((longlong *)(param_1 + 0x30),local_188,lVar13 + 0x28);
      lVar21 = local_178;
      if (((*(char *)(local_178 + 0x19) == '\0') &&
          (cVar6 = FUN_140020710(uVar25,lVar13 + 0x28,local_178 + 0x20), cVar6 == '\0')) &&
         (lVar21 != *(longlong *)(param_1 + 0x30))) {
        dVar26 = (double)(*(int *)(*plVar15 + 0x20) - *(int *)(param_2 + 0x30)) /
                 (double)*(int *)(param_2 + 0x38);
        dVar26 = (double)FUN_1402a8ee4((dVar5 - dVar26) * (double)*(int *)(param_2 + 0xc) +
                                       (double)*(int *)(param_2 + 4) * dVar26);
        dVar27 = (double)((*(int *)(*plVar15 + 0x24) + *(int *)(*plVar15 + 0x20)) -
                         *(int *)(param_2 + 0x30)) / (double)*(int *)(param_2 + 0x38);
        FUN_1402a8ee4((dVar5 - dVar27) * (double)*(int *)(param_2 + 0xc) +
                      (double)*(int *)(param_2 + 4) * dVar27);
        uVar25 = *(undefined8 *)(param_1 + 0x28);
        local_298._0_4_ = (float)(int)dVar26;
        uVar7 = FUN_140105084(local_218);
        local_290 = 0;
        local_298 = CONCAT44(local_298._4_4_,1);
        FUN_140106624(uVar25,*(undefined8 *)(lVar21 + 0x40),uVar7);
      }
      plVar15 = plVar15 + 2;
    } while (plVar15 != plVar11);
  }
  uVar22 = local_284;
  iVar18 = 0x10;
  if (*(char *)(*(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180) + 0xc) != '\0') {
    iVar18 = 0x30;
    FUN_140106a78(*(undefined8 *)(param_1 + 0xe0));
    FUN_140106ed8(*(undefined8 *)(param_1 + 0xe0));
    uVar25 = *(undefined8 *)(param_1 + 0x28);
    uVar7 = *(undefined8 *)(param_1 + 0xe0);
    local_298._0_4_ = (float)*(int *)(param_2 + 0xc);
    uVar8 = FUN_140105084(local_218);
    FUN_14010696c(uVar25,uVar8,uVar7);
    uVar25 = *(undefined8 *)(param_1 + 0x28);
    uVar7 = *(undefined8 *)(param_1 + 0xe0);
    local_298 = CONCAT44(local_298._4_4_,(float)*(int *)(param_2 + 0xc));
    uVar8 = FUN_140105084(local_218);
    FUN_14010696c(uVar25,uVar8,uVar7);
    FUN_140106ed8(*(undefined8 *)(param_1 + 0xe0));
  }
  fVar4 = DAT_140398620;
  uVar17 = 0;
  do {
    FUN_1402a8ee4((dVar5 - (double)((float)(int)uVar17 / (float)iVar18)) *
                  (double)*(int *)(param_2 + 0x10) +
                  (double)*(int *)(param_2 + 0x18) * (double)((float)(int)uVar17 / (float)iVar18));
    local_270 = *(ulonglong *)(param_1 + 0x28);
    if ((uVar17 & 1) == 0) {
      uVar25 = *(undefined8 *)(param_1 + 0xe8);
    }
    else {
      uVar25 = *(undefined8 *)(param_1 + 0xf0);
    }
    uVar7 = FUN_140105020(&local_258);
    uVar8 = FUN_140105020(&local_228);
    local_290 = 0;
    local_298 = CONCAT44(local_298._4_4_,fVar4);
    FUN_140106710(local_270,uVar8,uVar7,uVar25);
    fVar28 = DAT_1403987f0;
    uVar17 = uVar17 + 1;
  } while ((int)uVar17 <= iVar18);
  iVar18 = 0;
  fVar24 = 0.0;
  do {
    uVar25 = *(undefined8 *)(param_1 + 0x28);
    if ((iVar18 == 0x50) || (iVar18 == 0)) {
      uVar7 = *(undefined8 *)(param_1 + 0xe8);
    }
    else {
      uVar7 = *(undefined8 *)(param_1 + 0xf0);
    }
    dVar27 = (double)(fVar24 / fVar28);
    dVar26 = (double)FUN_1402a8ee4((double)*(int *)(param_2 + 0x20) * dVar27 +
                                   (double)*(int *)(param_2 + 0x28) * (dVar5 - dVar27));
    uVar8 = FUN_140105020(&local_270,(float)(int)dVar26);
    dVar26 = (double)FUN_1402a8ee4((double)*(int *)(param_2 + 0x28) * (dVar5 - dVar27) +
                                   (double)*(int *)(param_2 + 0x20) * dVar27);
    uVar9 = FUN_140105020(&local_258,(float)(int)dVar26);
    local_290 = 0;
    local_298 = CONCAT44(local_298._4_4_,fVar4);
    FUN_140106710(uVar25,uVar9,uVar8,uVar7);
    iVar18 = iVar18 + 0x28;
    fVar24 = (float)iVar18;
  } while (fVar24 < fVar28);
  uVar25 = *(undefined8 *)(param_1 + 0x28);
  uVar7 = *(undefined8 *)(param_1 + 0xe8);
  uVar8 = FUN_140105020(&local_270);
  uVar9 = FUN_140105020(&local_258);
  local_290 = 0;
  local_298 = CONCAT44(local_298._4_4_,fVar4);
  FUN_140106710(uVar25,uVar9,uVar8,uVar7);
  local_234 = 0;
  uVar16 = 0;
  local_270 = 0;
  uVar19 = 0;
  local_258 = 0;
  local_264 = 4;
  local_280 = 4;
  local_268 = 0;
  local_287 = '\0';
  local_278 = 0;
  local_260 = 0;
  uVar20 = 0x780;
  local_27c = 0x780;
  lVar21 = 0;
  local_230 = 0;
  lVar13 = 0;
  local_228 = 0;
  do {
    local_234 = local_234 & 0xff;
    if (*(int *)(param_2 + 0x34) < local_260) {
      local_234 = 1;
    }
    lVar2 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180);
    uVar12 = *(ulonglong *)(lVar2 + 0x370);
    local_288 = '\0';
    if (uVar16 < (ulonglong)((longlong)(*(longlong *)(lVar2 + 0x378) - uVar12) >> 4)) {
      lVar3 = *(longlong *)(uVar12 + lVar21);
      local_288 = '\0';
      if (*(int *)(lVar3 + 0x20) == local_278) {
        local_264 = *(int *)(lVar3 + 0x24);
        local_280 = *(int *)(lVar3 + 0x28);
        uVar20 = (longlong)(local_264 * 0x780) / (longlong)local_280;
        uVar12 = (longlong)(local_264 * 0x780) % (longlong)local_280 & 0xffffffff;
        local_27c = (uint)uVar20;
        uVar20 = uVar20 & 0xffffffff;
        local_288 = '\x01';
        uVar16 = uVar16 + 1;
        lVar21 = lVar21 + 0x10;
        local_270 = uVar16;
        local_230 = lVar21;
      }
    }
    local_286 = '\0';
    if (uVar19 < (ulonglong)(*(longlong *)(lVar2 + 0x3a8) - *(longlong *)(lVar2 + 0x3a0) >> 4)) {
      if (*(int *)(*(longlong *)(*(longlong *)(lVar2 + 0x3a0) + lVar13) + 0x20) == local_278) {
        local_286 = '\x01';
        uVar19 = uVar19 + 1;
        lVar13 = lVar13 + 0x10;
        local_258 = uVar19;
        local_228 = lVar13;
      }
    }
    local_238 = (int)uVar20 + local_260;
    if (*(int *)(param_2 + 0x30) <= local_238) {
      dVar26 = (double)(local_260 - *(int *)(param_2 + 0x30)) / (double)*(int *)(param_2 + 0x38);
      dVar26 = (double)FUN_1402a8ee4((dVar5 - dVar26) * (double)*(int *)(param_2 + 0xc) +
                                     (double)*(int *)(param_2 + 4) * dVar26,uVar12);
      uVar25 = *(undefined8 *)(param_1 + 0x28);
      uVar7 = *(undefined8 *)(param_1 + 0xe0);
      fVar28 = (float)(int)dVar26;
      uVar8 = FUN_140105020(local_190);
      uVar9 = FUN_140105020(local_170);
      local_290 = 0;
      local_298._0_4_ = fVar4;
      FUN_140106710(uVar25,uVar9,uVar8,uVar7);
      if (((local_278 == 1) && (local_287 != '\0')) &&
         ((lVar13 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180),
          *(char *)(lVar13 + 0x239) == '\0' && (*(char *)(lVar13 + 0x23a) != '\0')))) {
        FUN_140106a78(*(undefined8 *)(param_1 + 0xe0));
        FUN_140106ed8(*(undefined8 *)(param_1 + 0xe0));
        uVar25 = *(undefined8 *)(param_1 + 0x28);
        uVar7 = *(undefined8 *)(param_1 + 0xe0);
        fVar24 = (float)local_268;
        local_298._0_4_ = fVar24;
        uVar8 = FUN_140105084(local_f0);
        FUN_14010696c(uVar25,uVar8,uVar7);
        uVar25 = *(undefined8 *)(param_1 + 0x28);
        uVar7 = *(undefined8 *)(param_1 + 0xe0);
        local_298._0_4_ = fVar24;
        uVar8 = FUN_140105084(local_e0);
        FUN_14010696c(uVar25,uVar8,uVar7);
        FUN_140106ed8(*(undefined8 *)(param_1 + 0xe0));
      }
      local_287 = '\x01';
      local_268 = (int)dVar26;
      FUN_140105020(local_168);
      local_240 = *(longlong **)(param_1 + 200);
      FUN_140005450(local_208,local_278 + 1);
      uVar17 = uVar22 | 4;
      pppuVar14 = local_208;
      if (7 < local_1f0) {
        pppuVar14 = local_208[0];
      }
      puVar10 = (undefined8 *)FUN_1400f3188(0x20);
      local_1c8 = puVar10;
      if (puVar10 == (undefined8 *)0x0) {
        plVar11 = (longlong *)0x0;
      }
      else {
        *puVar10 = 0;
        puVar10[1] = 0;
        puVar10[2] = 0;
        puVar10[3] = 0;
        plVar11 = (longlong *)FUN_140101490();
        if (plVar11 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
          FUN_140005e10(0x80004005);
        }
        local_250 = (**(code **)(*plVar11 + 0x18))(plVar11);
        local_250 = local_250 + 0x18;
        if (pppuVar14 == (undefined8 ***)0x0) {
          lVar13 = 0;
LAB_140011a22:
          FUN_140005a10(&local_250,pppuVar14,lVar13);
        }
        else {
          if ((undefined8 ***)0xffff < pppuVar14) {
            lVar13 = -1;
            do {
              lVar13 = lVar13 + 1;
            } while (*(short *)((longlong)pppuVar14 + lVar13 * 2) != 0);
            goto LAB_140011a22;
          }
          FUN_140005890(&local_250,(ulonglong)pppuVar14 & 0xffff);
        }
        uVar17 = uVar22 | 5;
        local_d0 = (longlong *)(CONCAT44(local_d0._4_4_,uVar22) | 5);
        local_290 = CONCAT44(local_290._4_4_,1);
        local_298._0_4_ = extraout_EAX;
        local_298._4_4_ = extraout_var;
        plVar11 = (longlong *)
                  FUN_14010530c(puVar10,*(undefined8 *)(param_1 + 0x28),&local_250,local_240);
      }
      uVar22 = uVar17 | 2;
      local_284 = uVar22;
      local_240 = plVar11;
      local_c8 = plVar11;
      if ((uVar17 & 1) != 0) {
        uVar22 = uVar17 & 0xfffffffe | 2;
        LOCK();
        piVar1 = (int *)(local_250 + -8);
        iVar18 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        local_284 = uVar22;
        if (iVar18 < 2) {
          (**(code **)(**(longlong **)(local_250 + -0x18) + 8))();
        }
      }
      FUN_140002a40(local_208);
      (**(code **)(*(longlong *)plVar11[3] + 0x18))((longlong *)plVar11[3],1);
      uVar25 = *(undefined8 *)(param_1 + 0x28);
      uVar7 = *(undefined8 *)(param_1 + 0xd8);
      uVar8 = FUN_140105020();
      local_298 = (ulonglong)local_298._4_4_ << 0x20;
      FUN_14010686c(uVar25,uVar8,plVar11,uVar7);
      if (local_286 != '\0') {
        uVar25 = *(undefined8 *)(param_1 + 0x28);
        uVar7 = *(undefined8 *)(param_1 + 0xd8);
        local_298 = CONCAT44(local_298._4_4_,fVar28);
        uVar8 = FUN_140105084(local_100);
        FUN_14010696c(uVar25,uVar8,uVar7);
      }
      if (local_288 != '\0') {
        if ((((DAT_1404066cc - 0x8016U & 0xfffffffd) == 0) && (*(char *)(param_1 + 0x68) != '\0'))
           && (*(longlong *)(param_1 + 0xb8) ==
               *(longlong *)
                (*(longlong *)(*(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180) + 0x370) + -0x10
                + local_230))) {
          uVar25 = *(undefined8 *)(param_1 + 0x28);
          uVar7 = *(undefined8 *)(param_1 + 0x280);
          local_298 = CONCAT44(local_298._4_4_,fVar28);
          uVar8 = FUN_140105084(local_188);
          FUN_14010696c(uVar25,uVar8,uVar7);
        }
        uVar20 = FUN_140105020(local_1b8);
        uVar25 = *(undefined8 *)(param_1 + 200);
        FUN_140005450(local_120,local_280);
        FUN_140005450(local_140,local_264);
        puVar10 = (undefined8 *)FUN_140008910(local_140,&DAT_140348c8c,1);
        local_160 = *puVar10;
        uStack_158 = puVar10[1];
        local_150 = puVar10[2];
        uStack_148 = puVar10[3];
        puVar10[2] = 0;
        puVar10[3] = 7;
        *(undefined2 *)puVar10 = 0;
        FUN_140007f40(local_1e8);
        uVar17 = uVar22 | 0x1e0;
        pppuVar14 = local_1e8;
        if (7 < local_1d0) {
          pppuVar14 = local_1e8[0];
        }
        puVar10 = (undefined8 *)FUN_1400f3188(0x20);
        local_1b0 = puVar10;
        if (puVar10 == (undefined8 *)0x0) {
          plVar11 = (longlong *)0x0;
        }
        else {
          *puVar10 = 0;
          puVar10[1] = 0;
          puVar10[2] = 0;
          puVar10[3] = 0;
          plVar11 = (longlong *)FUN_140101490();
          if (plVar11 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
            FUN_140005e10(0x80004005);
          }
          local_248 = (**(code **)(*plVar11 + 0x18))(plVar11);
          local_248 = local_248 + 0x18;
          if (pppuVar14 == (undefined8 ***)0x0) {
            lVar13 = 0;
LAB_140011d12:
            FUN_140005a10(&local_248,pppuVar14,lVar13);
          }
          else {
            if ((undefined8 ***)0xffff < pppuVar14) {
              lVar13 = -1;
              do {
                lVar13 = lVar13 + 1;
              } while (*(short *)((longlong)pppuVar14 + lVar13 * 2) != 0);
              goto LAB_140011d12;
            }
            FUN_140005890(&local_248,(ulonglong)pppuVar14 & 0xffff);
          }
          uVar17 = uVar22 | 0x1e8;
          local_d0 = (longlong *)(CONCAT44(local_d0._4_4_,uVar22) | 0x1e8);
          local_290 = CONCAT44(local_290._4_4_,1);
          local_298 = uVar20;
          plVar11 = (longlong *)
                    FUN_14010530c(puVar10,*(undefined8 *)(param_1 + 0x28),&local_248,uVar25);
        }
        uVar22 = uVar17 | 0x10;
        local_284 = uVar22;
        local_d0 = plVar11;
        if ((uVar17 & 8) != 0) {
          uVar22 = uVar17 & 0xfffffff7 | 0x10;
          LOCK();
          piVar1 = (int *)(local_248 + -8);
          iVar18 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          local_284 = uVar22;
          if (iVar18 < 2) {
            (**(code **)(**(longlong **)(local_248 + -0x18) + 8))();
          }
        }
        FUN_140002a40(local_1e8);
        FUN_140002a40(&local_160);
        FUN_140002a40(local_140);
        FUN_140002a40(local_120);
        (**(code **)(*(longlong *)plVar11[3] + 0x18))((longlong *)plVar11[3],1);
        uVar25 = *(undefined8 *)(param_1 + 0x28);
        uVar7 = *(undefined8 *)(param_1 + 0x120);
        uVar8 = FUN_140105020(local_1a8);
        local_298 = local_298 & 0xffffffff00000000;
        FUN_14010686c(uVar25,uVar8,plVar11,uVar7);
        (**(code **)(*plVar11 + 8))(plVar11,1);
      }
      iVar18 = local_260;
      iVar23 = 1;
      lVar13 = 0x780 / (longlong)local_280;
      uVar20 = 0x780 % (longlong)local_280;
      if ((int)lVar13 < (int)local_27c) {
        do {
          dVar26 = (double)(((int)lVar13 + iVar18) - *(int *)(param_2 + 0x30)) /
                   (double)*(int *)(param_2 + 0x38);
          FUN_1402a8ee4((dVar5 - dVar26) * (double)*(int *)(param_2 + 0xc) +
                        (double)*(int *)(param_2 + 4) * dVar26,uVar20 & 0xffffffff);
          uVar25 = *(undefined8 *)(param_1 + 0x28);
          uVar7 = *(undefined8 *)(param_1 + 0xe8);
          uVar8 = FUN_140105020(local_1a0);
          uVar9 = FUN_140105020();
          local_290 = 0;
          local_298._0_4_ = fVar4;
          FUN_140106710(uVar25,uVar9,uVar8,uVar7);
          uVar25 = *(undefined8 *)(param_1 + 0x28);
          uVar7 = *(undefined8 *)(param_1 + 0xe8);
          uVar8 = FUN_140105020(local_220);
          uVar9 = FUN_140105020();
          local_290 = 0;
          local_298 = CONCAT44(local_298._4_4_,fVar4);
          FUN_140106710(uVar25,uVar9,uVar8,uVar7);
          iVar23 = iVar23 + 1;
          lVar13 = (longlong)(iVar23 * 0x780) / (longlong)local_280;
          uVar20 = (longlong)(iVar23 * 0x780) % (longlong)local_280;
        } while ((int)lVar13 < (int)local_27c);
        uVar22 = local_284;
      }
      (**(code **)(*local_240 + 8))(local_240,1);
      uVar20 = (ulonglong)local_27c;
      lVar13 = local_228;
      uVar16 = local_270;
      uVar19 = local_258;
      lVar21 = local_230;
    }
    local_278 = local_278 + 1;
    local_260 = local_238;
    if ((char)local_234 != '\0') {
      lVar13 = *(longlong *)(param_1 + 8);
      if (*(char *)(lVar13 + 0x30) == '\0') {
        iVar18 = *(int *)(lVar13 + 0x28);
      }
      else {
        iVar18 = *(int *)(lVar13 + 0x2c);
      }
      if ((*(int *)(param_2 + 0x30) <= iVar18) && (iVar18 <= *(int *)(param_2 + 0x34))) {
        dVar26 = (double)(iVar18 - *(int *)(param_2 + 0x30)) / (double)*(int *)(param_2 + 0x38);
        FUN_1402a8ee4((double)*(int *)(param_2 + 0xc) * (dVar5 - dVar26) +
                      (double)*(int *)(param_2 + 4) * dVar26);
        uVar25 = *(undefined8 *)(param_1 + 0x28);
        uVar7 = *(undefined8 *)(param_1 + 0xf8);
        uVar8 = FUN_140105020(local_218);
        uVar9 = FUN_140105020();
        local_290 = 0;
        local_298 = CONCAT44(local_298._4_4_,fVar4);
        FUN_140106710(uVar25,uVar9,uVar8,uVar7);
      }
      return;
    }
  } while( true );
}


=== FUN_1400120e0 1400120e0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400120e0(longlong param_1,int *param_2)

{
  int *piVar1;
  int iVar2;
  longlong lVar3;
  bool bVar4;
  float fVar5;
  float fVar6;
  undefined8 uVar7;
  undefined8 uVar8;
  longlong lVar9;
  undefined8 *puVar10;
  longlong *plVar11;
  undefined8 uVar12;
  longlong lVar13;
  undefined8 *puVar14;
  undefined8 uVar15;
  float fVar16;
  float fVar17;
  float fVar18;
  float fVar19;
  double dVar20;
  float fVar21;
  float fVar22;
  float fVar23;
  undefined1 auStackY_1c8 [32];
  undefined2 *local_188;
  longlong local_180;
  undefined8 local_178;
  int *local_170;
  undefined1 local_168 [8];
  undefined1 local_160 [8];
  undefined1 local_158 [8];
  undefined8 *local_150;
  undefined1 local_148 [8];
  longlong *local_140;
  longlong *local_138;
  longlong *local_130;
  undefined8 local_128;
  undefined8 uStack_120;
  undefined8 local_118;
  undefined8 uStack_110;
  undefined8 local_108;
  undefined8 uStack_100;
  undefined8 local_f8;
  undefined8 uStack_f0;
  ulonglong local_e8;
  
  fVar6 = DAT_140398764;
  fVar5 = DAT_1403985e4;
  local_e8 = DAT_1403f19c0 ^ (ulonglong)auStackY_1c8;
  bVar4 = false;
  lVar3 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180);
  lVar13 = *(longlong *)(lVar3 + 0x3d8);
  lVar3 = *(longlong *)(lVar3 + 0x3e0);
  if (lVar13 != lVar3) {
    local_188 = (undefined2 *)(lVar13 + 0x39);
    local_170 = param_2;
    do {
      iVar2 = *(int *)((longlong)local_188 + -0x29);
      if ((param_2[0xc] <= iVar2) && (iVar2 <= param_2[0xd])) {
        dVar20 = (double)(iVar2 - param_2[0xc]) / (double)param_2[0xe];
        dVar20 = (double)FUN_1402a8ee4((DAT_140398678 - dVar20) * (double)param_2[3] +
                                       (double)param_2[1] * dVar20);
        fVar22 = (float)(*param_2 + -0x50);
        fVar21 = (float)(*param_2 + -0x14);
        uVar15 = *(undefined8 *)(param_1 + 0x28);
        uVar12 = *(undefined8 *)(param_1 + 0xd8);
        fVar23 = (float)(int)dVar20;
        uVar7 = FUN_140105020(local_168);
        uVar8 = FUN_140105020(local_160);
        FUN_140106710(uVar15,uVar8,uVar7,uVar12);
        local_128 = 0;
        uStack_120 = 0;
        local_118 = 0;
        uStack_110 = 0;
        local_108 = 0;
        uStack_100 = 0;
        local_f8 = 0;
        uStack_f0 = 0;
        CD2DSolidColorBrush::CD2DSolidColorBrush
                  ((CD2DSolidColorBrush *)&local_128,*(CRenderTarget **)(param_1 + 0x28),
                   (uint)CONCAT21(*local_188,*(undefined1 *)((longlong)local_188 + -1)),0xff,
                   (CD2DBrushProperties *)0x0,1);
        FUN_1401061e8(&local_128,*(undefined8 *)(param_1 + 0x28));
        fVar16 = (float)FUN_1400024c0(*(undefined4 *)((longlong)local_188 + -1));
        fVar17 = (float)FUN_1400024c0(0xff000000);
        fVar18 = (float)FUN_1400024c0(0xffffffff);
        fVar19 = fVar16 + fVar5;
        if (fVar16 <= fVar17) {
          fVar17 = (fVar17 + fVar5) / fVar19;
        }
        else {
          fVar17 = fVar19 / (fVar17 + fVar5);
        }
        if (fVar16 <= fVar18) {
          fVar19 = (fVar18 + fVar5) / fVar19;
        }
        else {
          fVar19 = fVar19 / (fVar18 + fVar5);
        }
        local_138 = (longlong *)0x0;
        local_140 = (longlong *)0x0;
        lVar9 = FUN_140105a08();
        FUN_140106aec(lVar9,0,0);
        (**(code **)(**(longlong **)(lVar9 + 0x18) + 0x50))(*(longlong **)(lVar9 + 0x18),&local_138)
        ;
        if (local_138 != (longlong *)0x0) {
          (**(code **)(*local_138 + 0x88))(local_138,&local_140);
          if (local_140 != (longlong *)0x0) {
            (**(code **)(*local_140 + 0x28))(local_140,CONCAT44(fVar23 - fVar6,fVar22),0);
            fVar16 = fVar21 - fVar6;
            (**(code **)(*local_140 + 0x50))(local_140,CONCAT44(fVar23 - fVar6,fVar16));
            (**(code **)(*local_140 + 0x50))(local_140,CONCAT44(fVar23,fVar21));
            (**(code **)(*local_140 + 0x50))(local_140,CONCAT44(fVar23 + fVar6,fVar16));
            (**(code **)(*local_140 + 0x50))(local_140,CONCAT44(fVar23 + fVar6,fVar22));
            (**(code **)(*local_140 + 0x40))(local_140,1);
            (**(code **)(*local_140 + 0x48))();
            plVar11 = *(longlong **)(*(longlong *)(param_1 + 0x28) + 8);
            (**(code **)(*plVar11 + 0xb8))(plVar11,local_138,uStack_100,0);
            plVar11 = *(longlong **)(*(longlong *)(param_1 + 0x28) + 8);
            (**(code **)(*plVar11 + 0xb0))
                      (plVar11,local_138,*(undefined8 *)(*(longlong *)(param_1 + 0xd8) + 0x28));
            (**(code **)(*local_140 + 0x10))();
            local_140 = (longlong *)0x0;
          }
          (**(code **)(*local_138 + 0x10))();
          local_138 = (longlong *)0x0;
        }
        local_130 = (longlong *)FUN_140105020(local_158);
        local_178 = *(undefined8 *)(param_1 + 0xd0);
        puVar14 = (undefined8 *)((longlong)local_188 + -0x21);
        if (7 < *(ulonglong *)((longlong)local_188 + -9)) {
          puVar14 = (undefined8 *)*puVar14;
        }
        puVar10 = (undefined8 *)FUN_1400f3188(0x20);
        local_150 = puVar10;
        if (puVar10 == (undefined8 *)0x0) {
          plVar11 = (longlong *)0x0;
        }
        else {
          *puVar10 = 0;
          puVar10[1] = 0;
          puVar10[2] = 0;
          puVar10[3] = 0;
          plVar11 = (longlong *)FUN_140101490();
          if (plVar11 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
            FUN_140005e10(0x80004005);
          }
          local_180 = (**(code **)(*plVar11 + 0x18))(plVar11);
          local_180 = local_180 + 0x18;
          if (puVar14 == (undefined8 *)0x0) {
            lVar9 = 0;
LAB_140012592:
            FUN_140005a10(&local_180,puVar14,lVar9);
          }
          else {
            if ((undefined8 *)0xffff < puVar14) {
              lVar9 = -1;
              do {
                lVar9 = lVar9 + 1;
              } while (*(short *)((longlong)puVar14 + lVar9 * 2) != 0);
              goto LAB_140012592;
            }
            FUN_140005890(&local_180,(ulonglong)puVar14 & 0xffff);
          }
          bVar4 = true;
          plVar11 = (longlong *)
                    FUN_14010530c(puVar10,*(undefined8 *)(param_1 + 0x28),&local_180,local_178);
        }
        local_130 = plVar11;
        if (bVar4) {
          bVar4 = false;
          LOCK();
          piVar1 = (int *)(local_180 + -8);
          iVar2 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar2 < 2) {
            (**(code **)(**(longlong **)(local_180 + -0x18) + 8))();
          }
        }
        (**(code **)(*(longlong *)plVar11[3] + 0x18))((longlong *)plVar11[3],0);
        (**(code **)(*(longlong *)plVar11[3] + 0x20))((longlong *)plVar11[3],2);
        (**(code **)(*(longlong *)plVar11[3] + 0x28))((longlong *)plVar11[3],1);
        local_178 = *(undefined8 *)(param_1 + 0x28);
        if (fVar19 <= fVar17) {
          uVar15 = *(undefined8 *)(param_1 + 0x278);
        }
        else {
          uVar15 = *(undefined8 *)(param_1 + 0x270);
        }
        uVar12 = FUN_140105020(local_148);
        FUN_14010686c(local_178,uVar12,plVar11,uVar15);
        (**(code **)(*plVar11 + 8))(plVar11,1);
        FUN_1401055fc(&local_128);
        param_2 = local_170;
      }
      lVar13 = lVar13 + 0x40;
      local_188 = local_188 + 0x20;
    } while (lVar13 != lVar3);
  }
  return;
}


=== FUN_140012730 140012730

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140012730(longlong param_1,longlong param_2)

{
  int *piVar1;
  undefined8 uVar2;
  undefined8 uVar3;
  float fVar4;
  undefined4 uVar5;
  double dVar6;
  float fVar7;
  float fVar8;
  undefined8 uVar9;
  ulonglong uVar10;
  undefined8 *puVar11;
  longlong *plVar12;
  undefined8 uVar13;
  int iVar14;
  longlong *plVar15;
  longlong lVar16;
  int iVar17;
  uint uVar18;
  uint uVar19;
  float fVar20;
  double dVar21;
  double dVar22;
  undefined1 auStack_1c8 [32];
  ulonglong local_1a8;
  undefined8 local_1a0;
  int local_198;
  longlong local_190;
  undefined8 local_188;
  longlong *local_180;
  undefined8 *local_178;
  undefined1 local_170 [8];
  undefined1 local_168 [8];
  undefined8 *local_160 [2];
  undefined1 local_150 [16];
  undefined8 local_140;
  undefined8 uStack_138;
  longlong *local_130 [2];
  short local_120 [16];
  short local_100 [16];
  short local_e0 [16];
  ulonglong local_c0;
  
  dVar6 = DAT_140398678;
  uVar5 = DAT_140398620;
  local_c0 = DAT_1403f19c0 ^ (ulonglong)auStack_1c8;
  uVar18 = 0;
  local_188 = (longlong *)((ulonglong)local_188 & 0xffffffff00000000);
  lVar16 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180);
  plVar15 = *(longlong **)(lVar16 + 0x388);
  local_180 = *(longlong **)(lVar16 + 0x390);
  if (plVar15 != local_180) {
    do {
      iVar14 = *(int *)(*plVar15 + 0x20);
      if ((*(int *)(param_2 + 0x30) <= iVar14) && (iVar14 <= *(int *)(param_2 + 0x34))) {
        dVar21 = (double)(iVar14 - *(int *)(param_2 + 0x30)) / (double)*(int *)(param_2 + 0x38);
        dVar21 = (double)FUN_1402a8ee4((dVar6 - dVar21) * (double)*(int *)(param_2 + 0xc) +
                                       (double)*(int *)(param_2 + 4) * dVar21);
        local_198 = (int)dVar21;
        if (((DAT_1404066cc - 0x8016U & 0xfffffffd) == 0) &&
           ((*(char *)(param_1 + 0x68) != '\0' && (*(longlong *)(param_1 + 0xb8) == *plVar15)))) {
          uVar2 = *(undefined8 *)(param_1 + 0x28);
          uVar3 = *(undefined8 *)(param_1 + 0x280);
          local_1a8 = CONCAT44(local_1a8._4_4_,(float)local_198);
          uVar9 = FUN_140105084(local_150);
          FUN_14010696c(uVar2,uVar9,uVar3);
        }
        FUN_140004260(local_120,0x10,L"x%.3f",*(undefined8 *)(*plVar15 + 0x28));
        uVar10 = FUN_140105020(local_168);
        uVar2 = *(undefined8 *)(param_1 + 200);
        puVar11 = (undefined8 *)FUN_1400f3188(0x20);
        local_160[0] = puVar11;
        if (puVar11 == (undefined8 *)0x0) {
          plVar12 = (longlong *)0x0;
        }
        else {
          *puVar11 = 0;
          puVar11[1] = 0;
          puVar11[2] = 0;
          puVar11[3] = 0;
          plVar12 = (longlong *)FUN_140101490();
          if (plVar12 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
            FUN_140005e10(0x80004005);
          }
          local_190 = (**(code **)(*plVar12 + 0x18))(plVar12);
          local_190 = local_190 + 0x18;
          if (local_120 < (short *)0x10000) {
            FUN_140005890(&local_190,(ulonglong)local_120 & 0xffff);
          }
          else {
            lVar16 = -1;
            do {
              lVar16 = lVar16 + 1;
            } while (local_120[lVar16] != 0);
            FUN_140005a10(&local_190,local_120);
          }
          local_188 = (longlong *)(CONCAT44(local_188._4_4_,uVar18) | 0x10);
          local_1a0 = CONCAT44(local_1a0._4_4_,1);
          local_1a8 = uVar10;
          plVar12 = (longlong *)
                    FUN_14010530c(puVar11,*(undefined8 *)(param_1 + 0x28),&local_190,uVar2);
          uVar18 = uVar18 | 0x10;
        }
        uVar19 = uVar18 & 0x10;
        uVar18 = uVar18 | 0x20;
        local_188 = plVar12;
        local_130[0] = plVar12;
        if (uVar19 != 0) {
          uVar18 = 0x20;
          LOCK();
          piVar1 = (int *)(local_190 + -8);
          iVar14 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar14 < 2) {
            (**(code **)(**(longlong **)(local_190 + -0x18) + 8))();
          }
        }
        (**(code **)(*(longlong *)plVar12[3] + 0x18))((longlong *)plVar12[3],1);
        uVar2 = *(undefined8 *)(param_1 + 0x28);
        uVar3 = *(undefined8 *)(param_1 + 0xd8);
        uVar9 = FUN_140105020(&local_140);
        local_1a8 = local_1a8 & 0xffffffff00000000;
        FUN_14010686c(uVar2,uVar9,plVar12,uVar3);
        uVar2 = *(undefined8 *)(param_1 + 0x28);
        uVar3 = *(undefined8 *)(param_1 + 0xd8);
        uVar9 = FUN_140105020(&local_178);
        uVar13 = FUN_140105020(local_170);
        local_1a0 = 0;
        local_1a8 = CONCAT44(local_1a8._4_4_,uVar5);
        FUN_140106710(uVar2,uVar13,uVar9,uVar3);
        (**(code **)(*local_188 + 8))(local_188,1);
      }
      plVar15 = plVar15 + 2;
    } while (plVar15 != local_180);
  }
  lVar16 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180);
  plVar15 = *(longlong **)(lVar16 + 0x340);
  local_180 = *(longlong **)(lVar16 + 0x348);
  if (plVar15 != local_180) {
    do {
      if (*(int *)(*plVar15 + 0x24) == **(int **)(*(longlong *)(param_1 + 8) + 0x130)) {
        iVar14 = *(int *)(*plVar15 + 0x20);
        if ((*(int *)(param_2 + 0x30) <= iVar14) && (iVar14 <= *(int *)(param_2 + 0x34))) {
          dVar21 = (double)(iVar14 - *(int *)(param_2 + 0x30)) / (double)*(int *)(param_2 + 0x38);
          dVar21 = (double)FUN_1402a8ee4((dVar6 - dVar21) * (double)*(int *)(param_2 + 0xc) +
                                         (double)*(int *)(param_2 + 4) * dVar21);
          local_198 = (int)dVar21;
          if (((DAT_1404066cc - 0x8016U & 0xfffffffd) == 0) &&
             ((*(char *)(param_1 + 0x68) != '\0' && (*(longlong *)(param_1 + 0xb8) == *plVar15)))) {
            uVar2 = *(undefined8 *)(param_1 + 0x28);
            uVar3 = *(undefined8 *)(param_1 + 0x280);
            local_1a8 = CONCAT44(local_1a8._4_4_,(float)local_198);
            uVar9 = FUN_140105084(local_150);
            FUN_14010696c(uVar2,uVar9,uVar3);
          }
          FUN_140004260(local_100,0x10,L"%.3f",*(undefined8 *)(*plVar15 + 0x28));
          uVar10 = FUN_140105020(local_170);
          uVar2 = *(undefined8 *)(param_1 + 200);
          puVar11 = (undefined8 *)FUN_1400f3188(0x20);
          local_178 = puVar11;
          if (puVar11 == (undefined8 *)0x0) {
            plVar12 = (longlong *)0x0;
            uVar19 = uVar18;
          }
          else {
            *puVar11 = 0;
            puVar11[1] = 0;
            puVar11[2] = 0;
            puVar11[3] = 0;
            plVar12 = (longlong *)FUN_140101490();
            if (plVar12 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
              FUN_140005e10(0x80004005);
            }
            local_190 = (**(code **)(*plVar12 + 0x18))(plVar12);
            local_190 = local_190 + 0x18;
            if (local_100 < (short *)0x10000) {
              FUN_140005890(&local_190,(ulonglong)local_100 & 0xffff);
            }
            else {
              lVar16 = -1;
              do {
                lVar16 = lVar16 + 1;
              } while (local_100[lVar16] != 0);
              FUN_140005a10(&local_190,local_100);
            }
            local_188 = (longlong *)(CONCAT44(local_188._4_4_,uVar18) | 4);
            local_1a0 = CONCAT44(local_1a0._4_4_,1);
            local_1a8 = uVar10;
            plVar12 = (longlong *)
                      FUN_14010530c(puVar11,*(undefined8 *)(param_1 + 0x28),&local_190,uVar2);
            uVar19 = uVar18 | 4;
          }
          uVar18 = uVar19 | 8;
          local_188 = plVar12;
          local_140 = plVar12;
          if ((uVar19 & 4) != 0) {
            uVar18 = uVar19 & 0xfffffffb | 8;
            LOCK();
            piVar1 = (int *)(local_190 + -8);
            iVar14 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar14 < 2) {
              (**(code **)(**(longlong **)(local_190 + -0x18) + 8))();
            }
          }
          (**(code **)(*(longlong *)plVar12[3] + 0x18))((longlong *)plVar12[3],1);
          uVar2 = *(undefined8 *)(param_1 + 0x28);
          uVar3 = *(undefined8 *)(param_1 + 0x130);
          uVar9 = FUN_140105020(local_130);
          local_1a8 = local_1a8 & 0xffffffff00000000;
          FUN_14010686c(uVar2,uVar9,plVar12,uVar3);
          uVar2 = *(undefined8 *)(param_1 + 0x28);
          uVar3 = *(undefined8 *)(param_1 + 0x130);
          uVar9 = FUN_140105020(local_160);
          uVar13 = FUN_140105020(local_168);
          local_1a0 = 0;
          local_1a8 = CONCAT44(local_1a8._4_4_,uVar5);
          FUN_140106710(uVar2,uVar13,uVar9,uVar3);
          (**(code **)(*local_188 + 8))(local_188,1);
        }
      }
      plVar15 = plVar15 + 2;
    } while (plVar15 != local_180);
  }
  lVar16 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180);
  plVar15 = *(longlong **)(lVar16 + 0x358);
  local_180 = *(longlong **)(lVar16 + 0x360);
  if (plVar15 != local_180) {
    do {
      iVar14 = *(int *)(*plVar15 + 0x20);
      if ((*(int *)(param_2 + 0x30) <= iVar14) && (iVar14 <= *(int *)(param_2 + 0x34))) {
        dVar21 = (double)(iVar14 - *(int *)(param_2 + 0x30)) / (double)*(int *)(param_2 + 0x38);
        dVar21 = (double)FUN_1402a8ee4((dVar6 - dVar21) * (double)*(int *)(param_2 + 0xc) +
                                       (double)*(int *)(param_2 + 4) * dVar21);
        local_198 = (int)dVar21;
        if (((DAT_1404066cc - 0x8016U & 0xfffffffd) == 0) &&
           ((*(char *)(param_1 + 0x68) != '\0' && (*(longlong *)(param_1 + 0xb8) == *plVar15)))) {
          uVar2 = *(undefined8 *)(param_1 + 0x28);
          uVar3 = *(undefined8 *)(param_1 + 0x280);
          local_1a8 = CONCAT44(local_1a8._4_4_,(float)local_198);
          uVar9 = FUN_140105084(local_150);
          FUN_14010696c(uVar2,uVar9,uVar3);
        }
        FUN_140004260(local_e0,0x10,L"%.2f",*(undefined8 *)(*plVar15 + 0x28));
        uVar10 = FUN_140105020(local_170);
        uVar2 = *(undefined8 *)(param_1 + 200);
        puVar11 = (undefined8 *)FUN_1400f3188(0x20);
        local_178 = puVar11;
        if (puVar11 == (undefined8 *)0x0) {
          plVar12 = (longlong *)0x0;
        }
        else {
          *puVar11 = 0;
          puVar11[1] = 0;
          puVar11[2] = 0;
          puVar11[3] = 0;
          plVar12 = (longlong *)FUN_140101490();
          if (plVar12 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
            FUN_140005e10(0x80004005);
          }
          local_190 = (**(code **)(*plVar12 + 0x18))(plVar12);
          local_190 = local_190 + 0x18;
          if (local_e0 < (short *)0x10000) {
            FUN_140005890(&local_190,(ulonglong)local_e0 & 0xffff);
          }
          else {
            lVar16 = -1;
            do {
              lVar16 = lVar16 + 1;
            } while (local_e0[lVar16] != 0);
            FUN_140005a10(&local_190,local_e0);
          }
          local_188 = (longlong *)(CONCAT44(local_188._4_4_,uVar18) | 1);
          local_1a0 = CONCAT44(local_1a0._4_4_,1);
          local_1a8 = uVar10;
          plVar12 = (longlong *)
                    FUN_14010530c(puVar11,*(undefined8 *)(param_1 + 0x28),&local_190,uVar2);
          uVar18 = uVar18 | 1;
        }
        uVar19 = uVar18 | 2;
        local_188 = plVar12;
        local_140 = plVar12;
        if ((uVar18 & 1) != 0) {
          uVar19 = uVar18 & 0xfffffffe | 2;
          LOCK();
          piVar1 = (int *)(local_190 + -8);
          iVar14 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar14 < 2) {
            (**(code **)(**(longlong **)(local_190 + -0x18) + 8))();
          }
        }
        uVar18 = uVar19;
        (**(code **)(*(longlong *)plVar12[3] + 0x18))((longlong *)plVar12[3],1);
        uVar2 = *(undefined8 *)(param_1 + 0x28);
        uVar3 = *(undefined8 *)(param_1 + 0x128);
        uVar9 = FUN_140105020(local_130);
        local_1a8 = local_1a8 & 0xffffffff00000000;
        FUN_14010686c(uVar2,uVar9,plVar12,uVar3);
        uVar2 = *(undefined8 *)(param_1 + 0x28);
        uVar3 = *(undefined8 *)(param_1 + 0x128);
        uVar9 = FUN_140105020(local_160);
        uVar13 = FUN_140105020(local_168);
        local_1a0 = 0;
        local_1a8 = CONCAT44(local_1a8._4_4_,uVar5);
        FUN_140106710(uVar2,uVar13,uVar9,uVar3);
        (**(code **)(*local_188 + 8))(local_188,1);
      }
      plVar15 = plVar15 + 2;
    } while (plVar15 != local_180);
  }
  fVar8 = DAT_1403987b8;
  fVar7 = DAT_140398788;
  dVar21 = DAT_140398660;
  fVar4 = DAT_14039860c;
  lVar16 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180);
  plVar15 = *(longlong **)(lVar16 + 0x3c0);
  plVar12 = *(longlong **)(lVar16 + 0x3b8);
  local_180 = plVar15;
  if (plVar12 != plVar15) {
    do {
      iVar14 = *(int *)(*plVar12 + 0x20);
      if ((*(int *)(param_2 + 0x30) <= *(int *)(*plVar12 + 0x24) + iVar14) &&
         (iVar14 <= *(int *)(param_2 + 0x34))) {
        dVar22 = (double)(iVar14 - *(int *)(param_2 + 0x30)) / (double)*(int *)(param_2 + 0x38);
        dVar22 = (double)FUN_1402a8ee4((dVar6 - dVar22) * (double)*(int *)(param_2 + 0xc) +
                                       (double)*(int *)(param_2 + 4) * dVar22);
        iVar17 = (int)dVar22;
        dVar22 = (double)((*(int *)(*plVar12 + 0x24) + *(int *)(*plVar12 + 0x20)) -
                         *(int *)(param_2 + 0x30)) / (double)*(int *)(param_2 + 0x38);
        dVar22 = (double)FUN_1402a8ee4((dVar6 - dVar22) * (double)*(int *)(param_2 + 0xc) +
                                       (double)*(int *)(param_2 + 4) * dVar22);
        iVar14 = (int)dVar22;
        local_1a8 = local_1a8 & 0xffffffff00000000;
        FUN_140105084(&local_140);
        local_1a8 = CONCAT44(local_1a8._4_4_,(float)(iVar14 + 0x14));
        puVar11 = (undefined8 *)FUN_140105084(local_150);
        local_140 = (longlong *)*puVar11;
        uStack_138 = puVar11[1];
        FUN_14010696c(*(undefined8 *)(param_1 + 0x28),&local_140,*(undefined8 *)(param_1 + 0x278));
        if (((DAT_1404066cc - 0x8016U & 0xfffffffd) == 0) &&
           ((((*(char *)(param_1 + 0x68) != '\0' && (*(longlong *)(param_1 + 0xb8) == *plVar12)) &&
             (*(int *)(param_1 + 0xb0) == 0xf)) &&
            (*(float *)(param_1 + 0xa4) <= fVar4 && fVar4 != *(float *)(param_1 + 0xa4))))) {
          FUN_14010696c(*(undefined8 *)(param_1 + 0x28),&local_140,*(undefined8 *)(param_1 + 0x280))
          ;
        }
        local_1a8 = 0;
        FUN_14010678c(*(undefined8 *)(param_1 + 0x28),&local_140,*(undefined8 *)(param_1 + 0xe8));
        if (0x3c < iVar17 - iVar14) {
          local_1a8 = CONCAT44(local_1a8._4_4_,(float)(iVar17 + -0x1e));
          puVar11 = (undefined8 *)FUN_140105084(local_130);
          local_140 = (longlong *)*puVar11;
          uStack_138 = puVar11[1];
          FUN_14010696c(*(undefined8 *)(param_1 + 0x28),&local_140,*(undefined8 *)(param_1 + 0x278))
          ;
          if ((((DAT_1404066cc - 0x8016U & 0xfffffffd) == 0) && (*(char *)(param_1 + 0x68) != '\0'))
             && ((*(longlong *)(param_1 + 0xb8) == *plVar12 && (*(int *)(param_1 + 0xb0) == 0xe))))
          {
            FUN_14010696c(*(undefined8 *)(param_1 + 0x28),&local_140,
                          *(undefined8 *)(param_1 + 0x280));
          }
          local_1a8 = 0;
          FUN_14010678c(*(undefined8 *)(param_1 + 0x28),&local_140,*(undefined8 *)(param_1 + 0xe8));
          if (0x50 < (uint)(iVar17 - iVar14)) {
            fVar20 = (uStack_138._4_4_ - local_140._4_4_) - fVar7;
            if (fVar8 <= fVar20) {
              fVar20 = fVar8;
            }
            uVar2 = *(undefined8 *)(param_1 + 0x28);
            uVar3 = *(undefined8 *)(param_1 + 0xe8);
            uVar9 = FUN_140105020(local_170,((float)uStack_138 + (float)local_140) * fVar4,
                                  (float)((double)((uStack_138._4_4_ - local_140._4_4_) - fVar20) *
                                         dVar21) + local_140._4_4_ + fVar20);
            uVar13 = FUN_140105020(&local_178,((float)uStack_138 + (float)local_140) * fVar4);
            local_1a0 = 0;
            local_1a8 = CONCAT44(local_1a8._4_4_,uVar5);
            FUN_140106710(uVar2,uVar13,uVar9,uVar3);
            plVar15 = local_180;
          }
        }
        local_1a8 = CONCAT44(local_1a8._4_4_,(float)(iVar17 + -10));
        puVar11 = (undefined8 *)FUN_140105084(local_160);
        local_140 = (longlong *)*puVar11;
        uStack_138 = puVar11[1];
        FUN_14010696c(*(undefined8 *)(param_1 + 0x28),&local_140,*(undefined8 *)(param_1 + 0x278));
        if ((((DAT_1404066cc - 0x8016U & 0xfffffffd) == 0) && (*(char *)(param_1 + 0x68) != '\0'))
           && ((*(longlong *)(param_1 + 0xb8) == *plVar12 &&
               ((*(int *)(param_1 + 0xb0) == 0xf && (fVar4 <= *(float *)(param_1 + 0xa4))))))) {
          FUN_14010696c(*(undefined8 *)(param_1 + 0x28),&local_140,*(undefined8 *)(param_1 + 0x280))
          ;
        }
        local_1a8 = 0;
        FUN_14010678c(*(undefined8 *)(param_1 + 0x28),&local_140,*(undefined8 *)(param_1 + 0xe8));
      }
      plVar12 = plVar12 + 2;
    } while (plVar12 != plVar15);
  }
  return;
}


=== FUN_1400137e0 1400137e0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400137e0(longlong param_1,int *param_2)

{
  undefined8 uVar1;
  longlong *plVar2;
  bool bVar3;
  float fVar4;
  double dVar5;
  float fVar6;
  int iVar7;
  int iVar8;
  undefined8 uVar9;
  longlong lVar10;
  undefined8 *puVar11;
  int *piVar12;
  undefined8 uVar13;
  int iVar14;
  undefined1 *puVar15;
  longlong lVar16;
  int iVar17;
  undefined1 auVar18 [8];
  ulonglong uVar19;
  int iVar20;
  int iVar21;
  float *pfVar22;
  int *piVar23;
  longlong *plVar24;
  longlong lVar25;
  float fVar26;
  float fVar27;
  float fVar28;
  double dVar29;
  double dVar30;
  float fVar31;
  float fVar32;
  float fVar33;
  double dVar34;
  float fVar35;
  undefined1 auStack_298 [32];
  float local_278;
  char local_268;
  int local_264;
  longlong *local_260;
  int local_258;
  int local_254;
  undefined8 local_250;
  undefined8 local_248;
  undefined8 local_240;
  int *local_238;
  undefined8 local_230;
  undefined8 local_228;
  undefined8 local_220;
  undefined8 local_218;
  undefined8 local_210;
  longlong local_208;
  longlong *local_200;
  undefined1 local_1f8 [8];
  undefined1 local_1f0 [8];
  undefined1 local_1e8 [8];
  undefined1 local_1e0 [8];
  undefined1 local_1d8 [8];
  undefined1 local_1d0 [8];
  undefined1 local_1c8 [8];
  undefined1 local_1c0 [8];
  undefined1 local_1b8 [8];
  undefined1 local_1b0 [8];
  undefined1 local_1a8 [8];
  undefined1 local_1a0 [8];
  undefined1 local_198 [16];
  undefined1 local_188 [16];
  longlong *local_178;
  longlong *local_170;
  longlong *local_168;
  longlong *local_160;
  undefined8 *local_158;
  undefined8 uStack_150;
  undefined8 local_148;
  undefined1 local_140 [8];
  undefined8 uStack_138;
  undefined8 local_130;
  undefined1 local_128 [16];
  undefined8 *local_118;
  undefined1 local_110 [16];
  undefined8 *local_100;
  undefined1 local_f8 [16];
  undefined8 *local_e8;
  ulonglong local_e0;
  
  fVar6 = DAT_140398690;
  dVar5 = DAT_140398678;
  fVar4 = DAT_140398640;
  local_e0 = DAT_1403f19c0 ^ (ulonglong)auStack_298;
  lVar10 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180);
  local_260 = *(longlong **)(lVar10 + 0x328);
  local_200 = *(longlong **)(lVar10 + 0x330);
  if (local_260 != local_200) {
    fVar27 = DAT_140398620;
    fVar26 = DAT_14039860c;
    local_208 = param_1;
    fVar28 = DAT_1403985ec;
    do {
      plVar24 = local_260;
      lVar10 = *local_260;
      iVar20 = *(int *)(lVar10 + 0x24);
      if (iVar20 - 5U < 2) {
        local_258 = *(int *)(lVar10 + 0x4c);
        if (local_258 <= param_2[0xd]) {
          local_254 = *(int *)(*(longlong *)(*(longlong *)(lVar10 + 0x60) + -0x10) + 0x4c);
          iVar7 = param_2[0xc];
          if (iVar7 <= local_254) {
            if (iVar20 == 5) {
              dVar30 = (double)((float)*(int *)(lVar10 + 0x38) * fVar28);
              iVar20 = *param_2;
              iVar8 = param_2[2];
              dVar34 = (double)((float)(*(int *)(lVar10 + 0x3c) + *(int *)(lVar10 + 0x38)) * fVar28)
              ;
              dVar29 = (double)((float)(local_258 - iVar7) / (float)param_2[0xe]);
              iVar21 = (int)((dVar5 - dVar29) * (double)param_2[3] + dVar29 * (double)param_2[1]);
              dVar29 = (double)((float)(local_254 - iVar7) / (float)param_2[0xe]);
              iVar17 = (int)((dVar5 - dVar29) * (double)param_2[3] + dVar29 * (double)param_2[1]);
              iVar14 = iVar21 - iVar17;
              iVar7 = -iVar14;
              if (iVar7 < 0) {
                iVar7 = iVar14;
              }
              fVar26 = (float)iVar7 * 0.0;
              fVar28 = 0.0 - fVar26;
              fVar31 = (float)iVar17;
              uStack_138._0_4_ = fVar26 + 0.0;
              local_140 = (undefined1  [8])0x3f800000;
              uStack_138._4_4_ = (float)iVar7 + 0.0;
              local_130 = (undefined8 *)CONCAT44(fVar28 + 0.0 + fVar31,fVar28 * 0.0 + 0.0 + 0.0);
              FUN_1401070dc(*(undefined8 *)(param_1 + 0x198),local_140);
              uVar1 = *(undefined8 *)(param_1 + 0x28);
              uVar13 = *(undefined8 *)(param_1 + 0x198);
              local_278 = (float)iVar21;
              uVar9 = FUN_140105084(local_198,
                                    (float)(int)((float)((dVar5 - dVar30) * (double)iVar20 +
                                                        dVar30 * (double)iVar8) + fVar27),fVar31,
                                    (float)(int)((float)((dVar5 - dVar34) * (double)iVar20 +
                                                        (double)iVar8 * dVar34) - fVar27));
              FUN_14010696c(uVar1,uVar9,uVar13);
              plVar24 = local_260;
            }
            else {
              if ((iVar20 != 6) || (*(longlong *)(lVar10 + 0x80) == 0)) goto LAB_140014ef3;
              if (DAT_1404066d9 != '\0') {
                local_160 = (longlong *)0x0;
                local_168 = (longlong *)0x0;
                lVar10 = FUN_140105a08();
                FUN_140106aec(lVar10,0,0);
                (**(code **)(**(longlong **)(lVar10 + 0x18) + 0x50))
                          (*(longlong **)(lVar10 + 0x18),&local_160);
                if (local_160 != (longlong *)0x0) {
                  (**(code **)(*local_160 + 0x88))(local_160,&local_168);
                  if (local_168 == (longlong *)0x0) {
                    (**(code **)(*local_160 + 0x10))();
                  }
                  else {
                    (**(code **)(*local_168 + 0x18))(local_168,1);
                    local_268 = '\x01';
                    local_158 = (undefined8 *)0x0;
                    uStack_150 = (undefined8 *)0x0;
                    local_148 = (undefined8 *)0x0;
                    piVar12 = *(int **)(*(longlong *)(*plVar24 + 0x80) + 0x18);
                    piVar23 = *(int **)(*(longlong *)(*plVar24 + 0x80) + 0x10);
                    local_238 = piVar12;
                    if (piVar23 != piVar12) {
                      pfVar22 = (float *)(piVar23 + -7);
                      do {
                        if (local_268 == '\0') {
                          uVar1 = *(undefined8 *)(*(longlong *)(param_1 + 0x20) + 0x180);
                          FUN_140048b30(uVar1,*piVar23);
                          iVar7 = FUN_140048bd0(uVar1);
                          FUN_140048b30(uVar1,*piVar23);
                          iVar8 = FUN_140048bd0(uVar1);
                          fVar26 = pfVar22[-2];
                          FUN_140048b30(uVar1,fVar26);
                          local_264 = FUN_140048bd0(uVar1);
                          FUN_140048b30(uVar1,fVar26);
                          iVar14 = FUN_140048bd0(uVar1);
                          iVar20 = local_264;
                          if (pfVar22[8] < pfVar22[-1] || pfVar22[8] == pfVar22[-1]) {
                            puVar11 = (undefined8 *)FUN_140105020(local_1e0);
                            if (uStack_150 == local_148) {
                              FUN_140020ea0(&local_158,uStack_150,puVar11);
                            }
                            else {
                              *uStack_150 = *puVar11;
                              uStack_150 = uStack_150 + 1;
                            }
                            dVar30 = (double)(((float)iVar7 - (float)param_2[0xc]) /
                                             (float)param_2[0xe]);
                            puVar11 = (undefined8 *)
                                      FUN_140105020(local_1d8,
                                                    (float)(param_2[2] - *param_2) * pfVar22[8] +
                                                    (float)*param_2,
                                                    (float)((dVar5 - dVar30) * (double)param_2[3] +
                                                           (double)param_2[1] * dVar30));
                            if (uStack_150 == local_148) {
                              FUN_140020ea0(&local_158,uStack_150,puVar11);
                            }
                            else {
                              *uStack_150 = *puVar11;
                              uStack_150 = uStack_150 + 1;
                            }
                            dVar30 = (double)(((float)*piVar23 - (float)param_2[0xc]) /
                                             (float)param_2[0xe]);
                            puVar11 = (undefined8 *)
                                      FUN_140105020(local_1d0,
                                                    (float)(param_2[2] - *param_2) * pfVar22[8] +
                                                    (float)*param_2,
                                                    (float)((dVar5 - dVar30) * (double)param_2[3] +
                                                           (double)param_2[1] * dVar30));
                            if (uStack_150 == local_148) {
                              FUN_140020ea0(&local_158,uStack_150,puVar11);
                            }
                            else {
                              *uStack_150 = *puVar11;
                              uStack_150 = uStack_150 + 1;
                            }
                          }
                          else {
                            puVar11 = (undefined8 *)FUN_140105020(local_1f8);
                            if (uStack_150 == local_148) {
                              FUN_140020ea0(&local_158,uStack_150,puVar11);
                            }
                            else {
                              *uStack_150 = *puVar11;
                              uStack_150 = uStack_150 + 1;
                            }
                            dVar30 = (double)(((float)iVar14 - (float)param_2[0xc]) /
                                             (float)param_2[0xe]);
                            puVar11 = (undefined8 *)
                                      FUN_140105020(local_1f0,
                                                    (float)(param_2[2] - *param_2) * pfVar22[-1] +
                                                    (float)*param_2,
                                                    (float)((dVar5 - dVar30) * (double)param_2[3] +
                                                           (double)param_2[1] * dVar30));
                            if (uStack_150 == local_148) {
                              FUN_140020ea0(&local_158,uStack_150,puVar11);
                            }
                            else {
                              *uStack_150 = *puVar11;
                              uStack_150 = uStack_150 + 1;
                            }
                            dVar30 = (double)(((float)iVar8 - (float)param_2[0xc]) /
                                             (float)param_2[0xe]);
                            puVar11 = (undefined8 *)
                                      FUN_140105020(local_1e8,
                                                    (float)(param_2[2] - *param_2) * pfVar22[8] +
                                                    (float)*param_2,
                                                    (float)((dVar5 - dVar30) * (double)param_2[3] +
                                                           (double)param_2[1] * dVar30));
                            if (uStack_150 == local_148) {
                              FUN_140020ea0(&local_158,uStack_150,puVar11);
                              iVar20 = local_264;
                            }
                            else {
                              *uStack_150 = *puVar11;
                              uStack_150 = uStack_150 + 1;
                              iVar20 = local_264;
                            }
                          }
                          fVar26 = pfVar22[9];
                          iVar17 = *param_2;
                          if (fVar26 < *pfVar22 || fVar26 == *pfVar22) {
                            dVar30 = (double)(((float)iVar8 - (float)param_2[0xc]) /
                                             (float)param_2[0xe]);
                            puVar11 = (undefined8 *)
                                      FUN_140105020(local_1b0,
                                                    (float)(param_2[2] - iVar17) * fVar26 +
                                                    (float)iVar17,
                                                    (float)((dVar5 - dVar30) * (double)param_2[3] +
                                                           (double)param_2[1] * dVar30));
                            if (uStack_150 == local_148) {
                              FUN_140020ea0(&local_158,uStack_150,puVar11);
                            }
                            else {
                              *uStack_150 = *puVar11;
                              uStack_150 = uStack_150 + 1;
                            }
                            dVar30 = (double)(((float)iVar14 - (float)param_2[0xc]) /
                                             (float)param_2[0xe]);
                            puVar11 = (undefined8 *)
                                      FUN_140105020(local_1a8,
                                                    (float)(param_2[2] - *param_2) * *pfVar22 +
                                                    (float)*param_2,
                                                    (float)((double)param_2[3] * (dVar5 - dVar30) +
                                                           (double)param_2[1] * dVar30));
                            if (uStack_150 == local_148) {
                              FUN_140020ea0(&local_158,uStack_150,puVar11);
                            }
                            else {
                              *uStack_150 = *puVar11;
                              uStack_150 = uStack_150 + 1;
                            }
                            fVar26 = ((float)(int)pfVar22[-2] - (float)param_2[0xc]) /
                                     (float)param_2[0xe];
                            iVar20 = param_2[3];
                            iVar7 = param_2[1];
                            iVar8 = *param_2;
                            iVar14 = param_2[2] - iVar8;
                            puVar15 = local_1a0;
                          }
                          else {
                            dVar30 = (double)(((float)*piVar23 - (float)param_2[0xc]) /
                                             (float)param_2[0xe]);
                            puVar11 = (undefined8 *)
                                      FUN_140105020(local_1c8,
                                                    (float)(param_2[2] - iVar17) * fVar26 +
                                                    (float)iVar17,
                                                    (float)((dVar5 - dVar30) * (double)param_2[3] +
                                                           (double)param_2[1] * dVar30));
                            if (uStack_150 == local_148) {
                              FUN_140020ea0(&local_158,uStack_150,puVar11);
                            }
                            else {
                              *uStack_150 = *puVar11;
                              uStack_150 = uStack_150 + 1;
                            }
                            dVar30 = (double)(((float)iVar7 - (float)param_2[0xc]) /
                                             (float)param_2[0xe]);
                            puVar11 = (undefined8 *)
                                      FUN_140105020(local_1c0,
                                                    (float)(param_2[2] - *param_2) * pfVar22[9] +
                                                    (float)*param_2,
                                                    (float)((double)param_2[3] * (dVar5 - dVar30) +
                                                           (double)param_2[1] * dVar30));
                            if (uStack_150 == local_148) {
                              FUN_140020ea0(&local_158,uStack_150,puVar11);
                            }
                            else {
                              *uStack_150 = *puVar11;
                              uStack_150 = uStack_150 + 1;
                            }
                            fVar26 = ((float)iVar20 - (float)param_2[0xc]) / (float)param_2[0xe];
                            iVar20 = param_2[3];
                            iVar7 = param_2[1];
                            iVar8 = *param_2;
                            iVar14 = param_2[2] - iVar8;
                            puVar15 = local_1b8;
                          }
                          puVar11 = (undefined8 *)
                                    FUN_140105020(puVar15,(float)iVar14 * *pfVar22 + (float)iVar8,
                                                  (float)((double)iVar20 * (dVar5 - (double)fVar26)
                                                         + (double)iVar7 * (double)fVar26));
                          if (uStack_150 == local_148) {
                            FUN_140020ea0(&local_158,uStack_150,puVar11);
                          }
                          else {
                            *uStack_150 = *puVar11;
                            uStack_150 = uStack_150 + 1;
                          }
                          (**(code **)(*local_168 + 0x28))(local_168,*local_158,0);
                          (**(code **)(*local_168 + 0x30))(local_168,local_158 + 1);
                          (**(code **)(*local_168 + 0x40))(local_168,1);
                          if (local_158 != uStack_150) {
                            uStack_150 = local_158;
                          }
                          piVar12 = local_238;
                          param_1 = local_208;
                        }
                        else {
                          local_268 = '\0';
                        }
                        piVar23 = piVar23 + 9;
                        pfVar22 = pfVar22 + 9;
                      } while (piVar23 != piVar12);
                      plVar24 = local_260;
                    }
                    (**(code **)(*local_168 + 0x48))();
                    uVar1 = *(undefined8 *)(param_1 + 0x28);
                    dVar30 = (double)(((float)local_258 - (float)param_2[0xc]) / (float)param_2[0xe]
                                     );
                    local_278 = (float)((dVar5 - dVar30) * (double)param_2[3] +
                                       dVar30 * (double)param_2[1]);
                    uVar13 = FUN_140105084(local_188);
                    FUN_140106c48(uVar1,uVar13,0);
                    plVar2 = *(longlong **)(*(longlong *)(param_1 + 0x28) + 8);
                    (**(code **)(*plVar2 + 0xb8))
                              (plVar2,local_160,
                               *(undefined8 *)(*(longlong *)(param_1 + 0x1a0) + 0x28),0);
                    FUN_140106c24(*(undefined8 *)(param_1 + 0x28));
                    (**(code **)(*local_168 + 0x10))();
                    local_168 = (longlong *)0x0;
                    if (local_158 != (undefined8 *)0x0) {
                      uVar19 = ((longlong)local_148 - (longlong)local_158 >> 3) * 8;
                      if (0xfff < uVar19) {
                        if (0x1f < (ulonglong)((longlong)local_158 + (-8 - local_158[-1]))) {
                    /* WARNING: Subroutine does not return */
                          FUN_1402a2d34(local_158[-1],uVar19 + 0x27);
                        }
                      }
                      FUN_140004c40();
                    }
                    fVar26 = DAT_14039860c;
                    (**(code **)(*local_160 + 0x10))();
                  }
                }
              }
              bVar3 = true;
              fVar28 = 0.0;
              local_128 = ZEXT816(0);
              local_130 = (undefined8 *)0x0;
              local_e8 = (undefined8 *)0x0;
              local_100 = (undefined8 *)0x0;
              local_118 = (undefined8 *)0x0;
              piVar12 = *(int **)(*(longlong *)(*plVar24 + 0x80) + 0x18);
              piVar23 = *(int **)(*(longlong *)(*plVar24 + 0x80) + 0x10);
              local_110._0_8_ = 0;
              lVar10 = 0;
              lVar16 = local_110._0_8_;
              _local_140 = local_128;
              local_110 = local_128;
              local_f8 = local_128;
              if (piVar23 != piVar12) {
                pfVar22 = (float *)(piVar23 + -7);
                uStack_138 = (undefined8 *)0x0;
                auVar18 = (undefined1  [8])uStack_138;
                local_110 = local_128;
                do {
                  if (bVar3) {
                    bVar3 = false;
                    dVar30 = (double)((float)(*piVar23 - param_2[0xc]) / (float)param_2[0xe]);
                    fVar28 = (float)((dVar5 - dVar30) * (double)param_2[3] +
                                    (double)param_2[1] * dVar30);
                  }
                  else {
                    dVar30 = (double)((float)((int)pfVar22[-2] - param_2[0xc]) / (float)param_2[0xe]
                                     );
                    fVar33 = (float)((dVar5 - dVar30) * (double)param_2[3] +
                                    (double)param_2[1] * dVar30);
                    dVar30 = (double)((float)((int)pfVar22[0xb] - param_2[0xc]) /
                                     (float)param_2[0xe]);
                    fVar35 = (float)((dVar5 - dVar30) * (double)param_2[3] +
                                    (double)param_2[1] * dVar30);
                    fVar27 = (float)(param_2[2] - *param_2);
                    fVar31 = (float)*param_2;
                    fVar32 = (pfVar22[-1] + *pfVar22) * fVar27 * fVar26 + fVar31;
                    fVar27 = pfVar22[-1] * fVar27 + fVar31 + fVar4;
                    local_230 = CONCAT44(fVar33,fVar27);
                    if (auVar18 == (undefined1  [8])local_130) {
                      FUN_140020ea0(local_140,fVar31,&local_230);
                    }
                    else {
                      local_230 = CONCAT44(fVar33,fVar27);
                      *(undefined8 *)auVar18 = local_230;
                      uStack_138 = (undefined8 *)((longlong)uStack_138 + 8);
                    }
                    fVar27 = ((float)(param_2[2] - *param_2) * *pfVar22 + (float)*param_2) - fVar4;
                    local_228 = CONCAT44(fVar33,fVar27);
                    if ((undefined8 *)local_f8._8_8_ == local_e8) {
                      FUN_140020ea0(local_f8,local_f8._8_8_,&local_228);
                    }
                    else {
                      local_228 = CONCAT44(fVar33,fVar27);
                      *(undefined8 *)local_f8._8_8_ = local_228;
                      local_f8._8_8_ = (undefined8 *)(local_f8._8_8_ + 8);
                    }
                    fVar27 = fVar32 + fVar6;
                    local_220 = CONCAT44(fVar33,fVar27);
                    if ((undefined8 *)local_110._8_8_ == local_100) {
                      FUN_140020ea0(local_110,local_110._8_8_,&local_220);
                    }
                    else {
                      local_220 = CONCAT44(fVar33,fVar27);
                      *(undefined8 *)local_110._8_8_ = local_220;
                      local_110._8_8_ = (undefined8 *)(local_110._8_8_ + 8);
                    }
                    fVar32 = fVar32 - fVar6;
                    local_218 = CONCAT44(fVar33,fVar32);
                    if ((undefined8 *)local_128._8_8_ == local_118) {
                      FUN_140020ea0(local_128,local_128._8_8_,&local_218);
                    }
                    else {
                      local_218 = CONCAT44(fVar33,fVar32);
                      *(undefined8 *)local_128._8_8_ = local_218;
                      local_128._8_8_ = (undefined8 *)(local_128._8_8_ + 8);
                    }
                    if (*(char *)(pfVar22 + 0xe) == '\0') {
                      lVar16 = local_110._0_8_;
                      auVar18 = (undefined1  [8])uStack_138;
                      lVar10 = local_128._0_8_;
                    }
                    else {
                      fVar27 = (float)(param_2[2] - *param_2);
                      fVar31 = (float)*param_2;
                      fVar26 = (pfVar22[8] + pfVar22[9]) * fVar27 * fVar26 + fVar31;
                      dVar30 = (double)((float)(*piVar23 - param_2[0xc]) / (float)param_2[0xe]);
                      fVar32 = (float)((double)param_2[3] * (dVar5 - dVar30) +
                                      (double)param_2[1] * dVar30);
                      fVar27 = pfVar22[8] * fVar27 + fVar31 + fVar4;
                      local_210 = CONCAT44(fVar32,fVar27);
                      if (uStack_138 == local_130) {
                        FUN_140020ea0(local_140,uStack_138,&local_210);
                      }
                      else {
                        local_210 = CONCAT44(fVar32,fVar27);
                        *uStack_138 = local_210;
                        uStack_138 = uStack_138 + 1;
                      }
                      fVar27 = ((float)(param_2[2] - *param_2) * pfVar22[9] + (float)*param_2) -
                               fVar4;
                      local_250 = CONCAT44(fVar32,fVar27);
                      if ((undefined8 *)local_f8._8_8_ == local_e8) {
                        FUN_140020ea0(local_f8,local_f8._8_8_,&local_250);
                      }
                      else {
                        local_250 = CONCAT44(fVar32,fVar27);
                        *(undefined8 *)local_f8._8_8_ = local_250;
                        local_f8._8_8_ = (undefined8 *)(local_f8._8_8_ + 8);
                      }
                      fVar27 = fVar26 + fVar6;
                      local_248 = CONCAT44(fVar32,fVar27);
                      if ((undefined8 *)local_110._8_8_ == local_100) {
                        FUN_140020ea0(local_110,local_110._8_8_,&local_248);
                      }
                      else {
                        local_248 = CONCAT44(fVar32,fVar27);
                        *(undefined8 *)local_110._8_8_ = local_248;
                        local_110._8_8_ = (undefined8 *)(local_110._8_8_ + 8);
                      }
                      fVar26 = fVar26 - fVar6;
                      local_240 = CONCAT44(fVar32,fVar26);
                      if ((undefined8 *)local_128._8_8_ == local_118) {
                        FUN_140020ea0(local_128,local_128._8_8_,&local_240);
                      }
                      else {
                        local_240 = CONCAT44(fVar32,fVar26);
                        *(undefined8 *)local_128._8_8_ = local_240;
                        local_128._8_8_ = (undefined8 *)(local_128._8_8_ + 8);
                      }
                      FUN_1400202e0(local_f8,local_f8._8_8_,uStack_138,
                                    (longlong)uStack_138 - (longlong)local_140 >> 3);
                      FUN_1400202e0(local_128,local_128._8_8_,local_110._8_8_,
                                    (longlong)(local_110._8_8_ - local_110._0_8_) >> 3);
                      fVar28 = fVar28 - fVar35;
                      fVar26 = fVar28 * 0.0;
                      fVar27 = 0.0 - fVar26;
                      local_158 = (undefined8 *)0x3f800000;
                      uStack_150 = (undefined8 *)CONCAT44(fVar28 + 0.0,fVar26 + 0.0);
                      local_148 = (undefined8 *)
                                  CONCAT44(fVar27 + 0.0 + fVar35,fVar27 * 0.0 + 0.0 + 0.0);
                      FUN_1401070dc(*(undefined8 *)(param_1 + 400),&local_158);
                      local_170 = (longlong *)0x0;
                      local_178 = (longlong *)0x0;
                      lVar10 = FUN_140105a08();
                      FUN_140106aec(lVar10,0,0);
                      (**(code **)(**(longlong **)(lVar10 + 0x18) + 0x50))
                                (*(longlong **)(lVar10 + 0x18),&local_170);
                      if (local_170 != (longlong *)0x0) {
                        (**(code **)(*local_170 + 0x88))(local_170,&local_178);
                        if (local_178 != (longlong *)0x0) {
                          (**(code **)(*local_178 + 0x28))
                                    (local_178,*(undefined8 *)local_f8._0_8_,0);
                          (**(code **)(*local_178 + 0x30))
                                    (local_178,local_f8._0_8_ + 8,
                                     (int)((longlong)(local_f8._8_8_ - local_f8._0_8_) >> 3) + -1);
                          (**(code **)(*local_178 + 0x40))(local_178,1);
                          (**(code **)(*local_178 + 0x48))();
                          plVar24 = *(longlong **)(*(longlong *)(param_1 + 0x28) + 8);
                          (**(code **)(*plVar24 + 0xb8))
                                    (plVar24,local_170,
                                     *(undefined8 *)(*(longlong *)(param_1 + 400) + 0x70),0);
                          (**(code **)(*local_178 + 0x10))();
                          local_178 = (longlong *)0x0;
                        }
                        (**(code **)(*local_170 + 0x10))();
                        local_170 = (longlong *)0x0;
                      }
                      if (*(int *)(*local_260 + 0x34) != 0x23) {
                        lVar10 = FUN_140105a08();
                        FUN_140106aec(lVar10,0,0);
                        (**(code **)(**(longlong **)(lVar10 + 0x18) + 0x50))
                                  (*(longlong **)(lVar10 + 0x18),&local_170);
                        if (local_170 != (longlong *)0x0) {
                          (**(code **)(*local_170 + 0x88))(local_170,&local_178);
                          if (local_178 == (longlong *)0x0) {
                            (**(code **)(*local_170 + 0x10))();
                            local_170 = (longlong *)0x0;
                          }
                          else {
                            (**(code **)(*local_178 + 0x28))
                                      (local_178,*(undefined8 *)local_128._0_8_,0);
                            (**(code **)(*local_178 + 0x30))
                                      (local_178,local_128._0_8_ + 8,
                                       (int)((longlong)(local_128._8_8_ - local_128._0_8_) >> 3) +
                                       -1);
                            (**(code **)(*local_178 + 0x40))(local_178,1);
                            (**(code **)(*local_178 + 0x48))();
                            plVar24 = *(longlong **)(*(longlong *)(param_1 + 0x28) + 8);
                            (**(code **)(*plVar24 + 0xb8))
                                      (plVar24,local_170,
                                       *(undefined8 *)(*(longlong *)(param_1 + 0x170) + 0x28),0);
                            (**(code **)(*local_178 + 0x10))();
                            local_178 = (longlong *)0x0;
                            (**(code **)(*local_170 + 0x10))();
                            local_170 = (longlong *)0x0;
                          }
                        }
                      }
                      auVar18 = (undefined1  [8])uStack_138;
                      if (local_140 != (undefined1  [8])uStack_138) {
                        uStack_138 = (undefined8 *)local_140;
                        auVar18 = local_140;
                      }
                      if (local_f8._0_8_ != local_f8._8_8_) {
                        local_f8._8_8_ = local_f8._0_8_;
                      }
                      lVar16 = local_110._0_8_;
                      if (local_110._0_8_ != local_110._8_8_) {
                        local_110._8_8_ = local_110._0_8_;
                      }
                      lVar10 = local_128._0_8_;
                      if (local_128._0_8_ != local_128._8_8_) {
                        local_128._8_8_ = local_128._0_8_;
                      }
                      dVar30 = (double)((float)(*piVar23 - param_2[0xc]) / (float)param_2[0xe]);
                      fVar28 = (float)((double)param_2[3] * (dVar5 - dVar30) +
                                      (double)param_2[1] * dVar30);
                    }
                  }
                  piVar23 = piVar23 + 9;
                  pfVar22 = pfVar22 + 9;
                  fVar26 = DAT_14039860c;
                } while (piVar23 != piVar12);
                plVar24 = local_260;
                fVar27 = DAT_140398620;
              }
              if (lVar10 != 0) {
                uVar19 = ((longlong)local_118 - lVar10 >> 3) * 8;
                lVar25 = lVar10;
                if (0xfff < uVar19) {
                  lVar25 = *(longlong *)(lVar10 + -8);
                  if (0x1f < (lVar10 - lVar25) - 8U) {
                    /* WARNING: Subroutine does not return */
                    FUN_1402a2d34(lVar16,uVar19 + 0x27);
                  }
                }
                FUN_140004c40(lVar25);
                local_128 = ZEXT816(0);
                local_118 = (undefined8 *)0x0;
                lVar16 = local_110._0_8_;
              }
              if (lVar16 != 0) {
                uVar19 = ((longlong)local_100 - lVar16 >> 3) * 8;
                if (0xfff < uVar19) {
                  if (0x1f < (lVar16 - *(longlong *)(lVar16 + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
                    FUN_1402a2d34(*(longlong *)(lVar16 + -8),uVar19 + 0x27);
                  }
                }
                FUN_140004c40();
                local_110 = ZEXT816(0);
                local_100 = (undefined8 *)0x0;
              }
              if (local_f8._0_8_ != 0) {
                uVar19 = ((longlong)local_e8 - local_f8._0_8_ >> 3) * 8;
                if (0xfff < uVar19) {
                  if (0x1f < (local_f8._0_8_ - *(longlong *)(local_f8._0_8_ + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
                    FUN_1402a2d34(*(longlong *)(local_f8._0_8_ + -8),uVar19 + 0x27);
                  }
                }
                FUN_140004c40();
                local_f8 = ZEXT816(0);
                local_e8 = (undefined8 *)0x0;
              }
              if (local_140 != (undefined1  [8])0x0) {
                uVar19 = (longlong)local_130 - (longlong)local_140 & 0xfffffffffffffff8;
                if (0xfff < uVar19) {
                  if (0x1f < ((longlong)local_140 - *(longlong *)((longlong)local_140 + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
                    FUN_1402a2d34(*(longlong *)((longlong)local_140 + -8),uVar19 + 0x27);
                  }
                }
                FUN_140004c40();
              }
            }
            local_260 = plVar24;
            fVar26 = DAT_14039860c;
            fVar28 = DAT_1403985ec;
          }
        }
      }
LAB_140014ef3:
      local_260 = local_260 + 2;
    } while (local_260 != local_200);
  }
  return;
}


=== FUN_140015ab0 140015ab0

void FUN_140015ab0(longlong param_1,int *param_2,undefined8 *param_3)

{
  int iVar1;
  int iVar2;
  longlong *plVar3;
  longlong lVar4;
  undefined8 uVar5;
  undefined8 uVar6;
  float fVar7;
  float fVar8;
  double dVar9;
  undefined8 uVar10;
  int iVar11;
  longlong *plVar12;
  double dVar13;
  double dVar14;
  undefined1 local_78 [96];
  
  dVar9 = DAT_140398678;
  fVar8 = DAT_14039860c;
  fVar7 = DAT_1403985ec;
  if (param_3 == (undefined8 *)0x0) {
    param_3 = (undefined8 *)(*(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180) + 0x328);
  }
  plVar3 = (longlong *)param_3[1];
  for (plVar12 = (longlong *)*param_3; plVar12 != plVar3; plVar12 = plVar12 + 2) {
    lVar4 = *plVar12;
    if ((*(int *)(lVar4 + 0x24) != 8) || (*(int *)(lVar4 + 0x28) != 1)) {
      FUN_140015ab0(param_1,param_2,lVar4 + 0x58);
    }
    lVar4 = *plVar12;
    if (((*(int *)(lVar4 + 0x24) == 8) && (*(int *)(lVar4 + 0x28) == 1)) &&
       (*(int *)(lVar4 + 0x4c) <= param_2[0xd])) {
      iVar1 = param_2[0xc];
      iVar2 = *(int *)(*(longlong *)(*(longlong *)(lVar4 + 0x60) + -0x10) + 0x4c);
      if (iVar1 <= iVar2) {
        uVar5 = *(undefined8 *)(param_1 + 0x28);
        uVar6 = *(undefined8 *)(param_1 + 0x1e0);
        dVar13 = (double)(((float)*(int *)(lVar4 + 0x3c) * fVar8 + (float)*(int *)(lVar4 + 0x38)) *
                         fVar7);
        iVar11 = (int)((dVar9 - dVar13) * (double)*param_2 + (double)param_2[2] * dVar13);
        dVar13 = (double)((float)(*(int *)(lVar4 + 0x4c) - iVar1) / (float)param_2[0xe]);
        dVar14 = (double)((float)(iVar2 - iVar1) / (float)param_2[0xe]);
        uVar10 = FUN_140105084(local_78,(float)(iVar11 + -2),
                               (float)(int)((dVar9 - dVar14) * (double)param_2[3] +
                                           (double)param_2[1] * dVar14),(float)(iVar11 + 2),
                               (float)(int)((dVar9 - dVar13) * (double)param_2[3] +
                                           (double)param_2[1] * dVar13));
        FUN_14010696c(uVar5,uVar10,uVar6);
      }
    }
  }
  return;
}


=== FUN_140015d10 140015d10

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140015d10(longlong param_1,int *param_2,longlong *param_3)

{
  undefined8 uVar1;
  undefined8 uVar2;
  longlong *plVar3;
  bool bVar4;
  float fVar5;
  float fVar6;
  double dVar7;
  float fVar8;
  float fVar9;
  float fVar10;
  undefined8 uVar11;
  undefined8 uVar12;
  longlong lVar13;
  ulonglong uVar14;
  longlong *plVar15;
  undefined8 *puVar16;
  longlong lVar17;
  float *pfVar18;
  longlong *plVar19;
  double dVar20;
  float fVar21;
  float fVar22;
  float fVar23;
  float fVar24;
  undefined1 auStack_1f8 [32];
  float local_1d8;
  undefined8 local_1d0;
  longlong local_1c8;
  undefined8 local_1c0;
  undefined8 local_1b8;
  undefined8 local_1b0;
  undefined8 local_1a8;
  undefined8 local_1a0;
  undefined8 local_198;
  undefined8 local_190;
  undefined8 local_188;
  longlong *local_180;
  longlong local_178;
  longlong *local_170;
  undefined1 local_168 [8];
  undefined1 local_160 [8];
  longlong *local_158;
  longlong *local_150;
  undefined1 local_148 [16];
  undefined8 *local_138;
  undefined1 local_130 [16];
  undefined8 *local_120;
  undefined1 local_118 [16];
  undefined8 *local_108;
  undefined1 local_100 [16];
  undefined8 *local_f0;
  ulonglong local_e8;
  
  fVar10 = DAT_1403987f0;
  fVar9 = DAT_140398780;
  fVar8 = DAT_140398690;
  dVar7 = DAT_140398678;
  fVar6 = DAT_140398640;
  fVar5 = DAT_14039860c;
  local_e8 = DAT_1403f19c0 ^ (ulonglong)auStack_1f8;
  if (param_3 == (longlong *)0x0) {
    param_3 = (longlong *)(*(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180) + 0x328);
  }
  local_180 = (longlong *)*param_3;
  plVar19 = (longlong *)param_3[1];
  if (local_180 != plVar19) {
    local_1c8 = param_1;
    local_170 = plVar19;
    do {
      plVar15 = local_180;
      puVar16 = (undefined8 *)0x0;
      lVar17 = *local_180;
      if ((*(int *)(lVar17 + 0x24) != 9) || (*(int *)(lVar17 + 0x28) != 1)) {
        FUN_140015d10(param_1,param_2,lVar17 + 0x58);
      }
      lVar17 = *plVar15;
      if ((((*(int *)(lVar17 + 0x24) == 9) && (*(int *)(lVar17 + 0x28) == 1)) &&
          (*(int *)(lVar17 + 0x4c) <= param_2[0xd])) &&
         ((param_2[0xc] <= *(int *)(*(longlong *)(*(longlong *)(lVar17 + 0x60) + -0x10) + 0x4c) &&
          (*(longlong *)(lVar17 + 0x80) != 0)))) {
        bVar4 = true;
        local_148 = ZEXT816(0);
        local_f0 = (undefined8 *)0x0;
        local_120 = (undefined8 *)0x0;
        local_108 = (undefined8 *)0x0;
        local_138 = (undefined8 *)0x0;
        lVar13 = *(longlong *)(*(longlong *)(lVar17 + 0x80) + 0x18);
        lVar17 = *(longlong *)(*(longlong *)(lVar17 + 0x80) + 0x10);
        local_178 = lVar13;
        local_130 = local_148;
        local_118 = local_148;
        local_100 = local_148;
        if (lVar17 != lVar13) {
          pfVar18 = (float *)(lVar17 + -0x1c);
          do {
            if (bVar4) {
              bVar4 = false;
            }
            else {
              dVar20 = (double)((float)((int)pfVar18[-2] - param_2[0xc]) / (float)param_2[0xe]);
              fVar23 = (float)((dVar7 - dVar20) * (double)param_2[3] + dVar20 * (double)param_2[1]);
              fVar22 = (float)(param_2[2] - *param_2);
              fVar21 = (float)*param_2;
              fVar24 = (pfVar18[-1] + *pfVar18) * fVar22 * fVar5 + fVar21;
              fVar21 = fVar22 * pfVar18[-1] + fVar21 + fVar6;
              local_1c0 = CONCAT44(fVar23,fVar21);
              if ((undefined8 *)local_100._8_8_ == puVar16) {
                FUN_140020ea0(local_100,local_100._8_8_,&local_1c0);
              }
              else {
                local_1c0 = CONCAT44(fVar23,fVar21);
                *(undefined8 *)local_100._8_8_ = local_1c0;
                local_100._8_8_ = (undefined8 *)(local_100._8_8_ + 8);
              }
              fVar21 = ((float)(param_2[2] - *param_2) * *pfVar18 + (float)*param_2) - fVar6;
              local_1b8 = CONCAT44(fVar23,fVar21);
              if ((undefined8 *)local_130._8_8_ == local_120) {
                FUN_140020ea0(local_130,local_130._8_8_,&local_1b8);
              }
              else {
                local_1b8 = CONCAT44(fVar23,fVar21);
                *(undefined8 *)local_130._8_8_ = local_1b8;
                local_130._8_8_ = (undefined8 *)(local_130._8_8_ + 8);
              }
              fVar21 = fVar24 + fVar8;
              local_1b0 = CONCAT44(fVar23,fVar21);
              if ((undefined8 *)local_118._8_8_ == local_108) {
                FUN_140020ea0(local_118,local_118._8_8_,&local_1b0);
              }
              else {
                local_1b0 = CONCAT44(fVar23,fVar21);
                *(undefined8 *)local_118._8_8_ = local_1b0;
                local_118._8_8_ = (undefined8 *)(local_118._8_8_ + 8);
              }
              fVar24 = fVar24 - fVar8;
              local_1a8 = CONCAT44(fVar23,fVar24);
              if ((undefined8 *)local_148._8_8_ == local_138) {
                FUN_140020ea0(local_148,local_148._8_8_,&local_1a8);
              }
              else {
                local_1a8 = CONCAT44(fVar23,fVar24);
                *(undefined8 *)local_148._8_8_ = local_1a8;
                local_148._8_8_ = (undefined8 *)(local_148._8_8_ + 8);
              }
              uVar1 = *(undefined8 *)(param_1 + 0x28);
              uVar2 = *(undefined8 *)(param_1 + 0x170);
              dVar20 = (double)((pfVar18[1] * fVar9) / fVar10);
              FUN_1402a8ee4((dVar7 - dVar20) * (double)param_2[10] + (double)param_2[8] * dVar20);
              uVar11 = FUN_140105020(local_168);
              dVar20 = (double)((pfVar18[10] * fVar9) / fVar10);
              FUN_1402a8ee4((dVar7 - dVar20) * (double)param_2[10] + dVar20 * (double)param_2[8]);
              uVar12 = FUN_140105020(local_160);
              local_1d0 = 0;
              local_1d8 = fVar8;
              FUN_140106710(uVar1,uVar12,uVar11,uVar2);
              lVar13 = local_178;
              param_1 = local_1c8;
              puVar16 = local_f0;
            }
            lVar17 = lVar17 + 0x24;
            pfVar18 = pfVar18 + 9;
          } while (lVar17 != lVar13);
          plVar15 = local_180;
          plVar19 = local_170;
        }
        lVar17 = *(longlong *)(*(longlong *)(*plVar15 + 0x80) + 0x18);
        fVar24 = (float)(param_2[2] - *param_2);
        fVar21 = (float)*param_2;
        fVar22 = (*(float *)(lVar17 + -0x20) + *(float *)(lVar17 + -0x1c)) * fVar24 * fVar5 + fVar21
        ;
        dVar20 = (double)((float)(*(int *)(lVar17 + -0x24) - param_2[0xc]) / (float)param_2[0xe]);
        fVar23 = (float)((double)param_2[3] * (dVar7 - dVar20) + (double)param_2[1] * dVar20);
        fVar21 = fVar24 * *(float *)(lVar17 + -0x20) + fVar21 + fVar6;
        local_1a0 = CONCAT44(fVar23,fVar21);
        if ((undefined8 *)local_100._8_8_ == puVar16) {
          FUN_140020ea0(local_100,local_100._8_8_,&local_1a0);
        }
        else {
          local_1a0 = CONCAT44(fVar23,fVar21);
          *(undefined8 *)local_100._8_8_ = local_1a0;
          local_100._8_8_ = (undefined8 *)(local_100._8_8_ + 8);
        }
        fVar21 = ((float)(param_2[2] - *param_2) * *(float *)(lVar17 + -0x1c) + (float)*param_2) -
                 fVar6;
        local_198 = CONCAT44(fVar23,fVar21);
        if ((undefined8 *)local_130._8_8_ == local_120) {
          FUN_140020ea0(local_130,local_130._8_8_,&local_198);
        }
        else {
          local_198 = CONCAT44(fVar23,fVar21);
          *(undefined8 *)local_130._8_8_ = local_198;
          local_130._8_8_ = (undefined8 *)(local_130._8_8_ + 8);
        }
        fVar21 = fVar22 + fVar8;
        local_190 = CONCAT44(fVar23,fVar21);
        if ((undefined8 *)local_118._8_8_ == local_108) {
          FUN_140020ea0(local_118,local_118._8_8_,&local_190);
        }
        else {
          local_190 = CONCAT44(fVar23,fVar21);
          *(undefined8 *)local_118._8_8_ = local_190;
          local_118._8_8_ = (undefined8 *)(local_118._8_8_ + 8);
        }
        fVar22 = fVar22 - fVar8;
        local_188 = CONCAT44(fVar23,fVar22);
        if ((undefined8 *)local_148._8_8_ == local_138) {
          FUN_140020ea0(local_148,local_148._8_8_,&local_188);
        }
        else {
          local_188 = CONCAT44(fVar23,fVar22);
          *(undefined8 *)local_148._8_8_ = local_188;
          local_148._8_8_ = (undefined8 *)(local_148._8_8_ + 8);
        }
        FUN_1400202e0(local_130,local_130._8_8_,local_100._8_8_,
                      (longlong)(local_100._8_8_ - local_100._0_8_) >> 3);
        FUN_1400202e0(local_148,local_148._8_8_,local_118._8_8_,
                      (longlong)(local_118._8_8_ - local_118._0_8_) >> 3);
        local_150 = (longlong *)0x0;
        local_158 = (longlong *)0x0;
        lVar17 = FUN_140105a08();
        FUN_140106aec(lVar17,0,0);
        (**(code **)(**(longlong **)(lVar17 + 0x18) + 0x50))
                  (*(longlong **)(lVar17 + 0x18),&local_150);
        if (local_150 == (longlong *)0x0) {
          lVar17 = local_1c8;
        }
        else {
          (**(code **)(*local_150 + 0x88))(local_150,&local_158);
          lVar17 = local_1c8;
          if (local_158 == (longlong *)0x0) {
            (**(code **)(*local_150 + 0x10))();
            local_150 = (longlong *)0x0;
          }
          else {
            (**(code **)(*local_158 + 0x28))(local_158,*(undefined8 *)local_130._0_8_,0);
            (**(code **)(*local_158 + 0x30))
                      (local_158,local_130._0_8_ + 8,
                       (int)((longlong)(local_130._8_8_ - local_130._0_8_) >> 3) + -1);
            (**(code **)(*local_158 + 0x40))(local_158,1);
            (**(code **)(*local_158 + 0x48))();
            lVar17 = local_1c8;
            plVar3 = *(longlong **)(*(longlong *)(local_1c8 + 0x28) + 8);
            (**(code **)(*plVar3 + 0xb8))
                      (plVar3,local_150,*(undefined8 *)(*(longlong *)(local_1c8 + 0x1e8) + 0x28),0);
            (**(code **)(*local_158 + 0x10))();
            local_158 = (longlong *)0x0;
            (**(code **)(*local_150 + 0x10))();
            local_150 = (longlong *)0x0;
          }
        }
        lVar13 = FUN_140105a08();
        FUN_140106aec(lVar13,0,0);
        (**(code **)(**(longlong **)(lVar13 + 0x18) + 0x50))
                  (*(longlong **)(lVar13 + 0x18),&local_150);
        if (local_150 != (longlong *)0x0) {
          (**(code **)(*local_150 + 0x88))(local_150,&local_158);
          if (local_158 != (longlong *)0x0) {
            (**(code **)(*local_158 + 0x28))(local_158,*(undefined8 *)local_148._0_8_,0);
            (**(code **)(*local_158 + 0x30))
                      (local_158,local_148._0_8_ + 8,
                       (int)((longlong)(local_148._8_8_ - local_148._0_8_) >> 3) + -1);
            (**(code **)(*local_158 + 0x40))(local_158,1);
            (**(code **)(*local_158 + 0x48))();
            plVar3 = *(longlong **)(*(longlong *)(lVar17 + 0x28) + 8);
            (**(code **)(*plVar3 + 0xb8))
                      (plVar3,local_150,*(undefined8 *)(*(longlong *)(lVar17 + 0x1f0) + 0x28),0);
            (**(code **)(*local_158 + 0x10))();
            local_158 = (longlong *)0x0;
          }
          (**(code **)(*local_150 + 0x10))();
          local_150 = (longlong *)0x0;
        }
        if (local_148._0_8_ != 0) {
          uVar14 = ((longlong)local_138 - local_148._0_8_ >> 3) * 8;
          if (0xfff < uVar14) {
            if (0x1f < (local_148._0_8_ - *(longlong *)(local_148._0_8_ + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
              FUN_1402a2d34(*(longlong *)(local_148._0_8_ + -8),uVar14 + 0x27);
            }
          }
          FUN_140004c40();
          local_148 = ZEXT816(0);
          local_138 = (undefined8 *)0x0;
        }
        if (local_118._0_8_ != 0) {
          uVar14 = ((longlong)local_108 - local_118._0_8_ >> 3) * 8;
          if (0xfff < uVar14) {
            if (0x1f < (local_118._0_8_ - *(longlong *)(local_118._0_8_ + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
              FUN_1402a2d34(*(longlong *)(local_118._0_8_ + -8),uVar14 + 0x27);
            }
          }
          FUN_140004c40();
          local_118 = ZEXT816(0);
          local_108 = (undefined8 *)0x0;
        }
        if (local_130._0_8_ != 0) {
          uVar14 = ((longlong)local_120 - local_130._0_8_ >> 3) * 8;
          if (0xfff < uVar14) {
            if (0x1f < (local_130._0_8_ - *(longlong *)(local_130._0_8_ + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
              FUN_1402a2d34(*(longlong *)(local_130._0_8_ + -8),uVar14 + 0x27);
            }
          }
          FUN_140004c40();
          local_130 = ZEXT816(0);
          local_120 = (undefined8 *)0x0;
        }
        if (local_100._0_8_ != 0) {
          uVar14 = (longlong)local_f0 - local_100._0_8_ & 0xfffffffffffffff8;
          if (0xfff < uVar14) {
            if (0x1f < (local_100._0_8_ - *(longlong *)(local_100._0_8_ + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
              FUN_1402a2d34(*(longlong *)(local_100._0_8_ + -8),uVar14 + 0x27);
            }
          }
          FUN_140004c40();
        }
        param_1 = local_1c8;
      }
      local_180 = plVar15 + 2;
    } while (local_180 != plVar19);
  }
  return;
}


=== FUN_140016760 140016760

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140016760(longlong param_1,int *param_2)

{
  float fVar1;
  float fVar2;
  double dVar3;
  float fVar4;
  float fVar5;
  float fVar6;
  int iVar7;
  undefined8 uVar8;
  undefined8 uVar9;
  longlong lVar10;
  undefined8 uVar11;
  int *piVar12;
  char cVar13;
  float *pfVar14;
  longlong *plVar15;
  longlong *plVar16;
  int *piVar17;
  longlong lVar18;
  float fVar19;
  float fVar20;
  double dVar21;
  float fVar22;
  float fVar23;
  undefined1 auStack_188 [32];
  float local_168;
  undefined8 local_160;
  char local_158;
  int local_154;
  int local_150;
  undefined4 local_14c;
  undefined8 local_148;
  float *local_140;
  longlong local_138;
  int *local_130;
  longlong *local_128;
  undefined1 local_120 [8];
  undefined1 local_118 [8];
  undefined1 local_110 [8];
  undefined1 local_108 [8];
  undefined1 local_100 [8];
  undefined1 local_f8 [8];
  longlong *local_f0;
  longlong *local_e8;
  ulonglong local_e0;
  
  fVar6 = DAT_1403987f0;
  fVar5 = DAT_140398780;
  fVar4 = DAT_140398690;
  dVar3 = DAT_140398678;
  fVar2 = DAT_140398620;
  fVar1 = DAT_14039860c;
  local_e0 = DAT_1403f19c0 ^ (ulonglong)auStack_188;
  lVar10 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180);
  plVar15 = *(longlong **)(lVar10 + 0x330);
  plVar16 = *(longlong **)(lVar10 + 0x328);
  local_138 = param_1;
  local_128 = plVar15;
  if (plVar16 != plVar15) {
    do {
      lVar10 = *plVar16;
      if ((((*(int *)(lVar10 + 0x24) == 10) && (*(int *)(lVar10 + 0x28) == 1)) &&
          (*(int *)(lVar10 + 0x4c) <= param_2[0xd])) &&
         ((param_2[0xc] <= *(int *)(*(longlong *)(*(longlong *)(lVar10 + 0x60) + -0x10) + 0x4c) &&
          (*(longlong *)(lVar10 + 0x80) != 0)))) {
        lVar18 = *(longlong *)(param_1 + 0x1d0);
        local_158 = '\x01';
        if (*(int *)(lVar10 + 0x34) - 1U < 0xf) {
          lVar18 = *(longlong *)(param_1 + 0x1f0 + (longlong)*(int *)(lVar10 + 0x34) * 8);
        }
        local_14c = FUN_140106a78(lVar18);
        if (*(int *)(*plVar16 + 0x34) == 0x23) {
          if ((**(char **)(*(longlong *)(param_1 + 8) + 0x128) == '\0') ||
             (*(char *)(*(longlong *)(param_1 + 8) + 0x30) != '\0')) goto LAB_140016d78;
          FUN_140106ed8(lVar18);
        }
        piVar12 = *(int **)(*(longlong *)(*plVar16 + 0x80) + 0x18);
        piVar17 = *(int **)(*(longlong *)(*plVar16 + 0x80) + 0x10);
        local_130 = piVar12;
        if (piVar17 != piVar12) {
          pfVar14 = (float *)(piVar17 + -8);
          cVar13 = '\x01';
          do {
            local_140 = pfVar14 + 9;
            if (cVar13 == '\0') {
              dVar21 = (double)((float)((int)pfVar14[-1] - param_2[0xc]) / (float)param_2[0xe]);
              fVar20 = (float)*param_2;
              local_e8 = (longlong *)0x0;
              local_f0 = (longlong *)0x0;
              fVar23 = (float)((dVar3 - dVar21) * (double)param_2[3] + (double)param_2[1] * dVar21);
              dVar21 = (double)((float)(*piVar17 - param_2[0xc]) / (float)param_2[0xe]);
              fVar22 = (float)((dVar3 - dVar21) * (double)param_2[3] + (double)param_2[1] * dVar21);
              fVar19 = (float)(param_2[2] - *param_2);
              local_154 = (int)((pfVar14[10] + *local_140) * fVar19 * fVar1 + fVar20);
              local_150 = (int)((pfVar14[1] + *pfVar14) * fVar19 * fVar1 + fVar20);
              fVar19 = (float)local_154;
              fVar20 = (float)local_150;
              local_148 = *(undefined8 *)(param_1 + 0x28);
              if (*(int *)(*plVar16 + 0x30) == 4) {
                uVar8 = FUN_140105020(local_120);
                uVar9 = FUN_140105020(local_118);
                local_160 = 0;
                local_168 = fVar4;
                FUN_140106710(local_148,uVar9,uVar8,lVar18);
              }
              else {
                uVar8 = FUN_140105020(local_110);
                uVar9 = FUN_140105020(local_108);
                local_160 = 0;
                local_168 = fVar2;
                FUN_140106710(local_148,uVar9,uVar8,lVar18);
                lVar10 = FUN_140105a08();
                FUN_140106aec(lVar10,0,0);
                (**(code **)(**(longlong **)(lVar10 + 0x18) + 0x50))
                          (*(longlong **)(lVar10 + 0x18),&local_e8);
                if (local_e8 != (longlong *)0x0) {
                  (**(code **)(*local_e8 + 0x88))(local_e8,&local_f0);
                  iVar7 = local_154;
                  if (local_f0 != (longlong *)0x0) {
                    if (*(int *)(*plVar16 + 0x30) == 5) {
                      (**(code **)(*local_f0 + 0x28))(local_f0,CONCAT44(fVar22 - fVar4,fVar19),0);
                      (**(code **)(*local_f0 + 0x50))(local_f0,CONCAT44(fVar22 + fVar4,fVar19));
                      (**(code **)(*local_f0 + 0x50))(local_f0,CONCAT44(fVar23 + fVar4,fVar20));
                      uVar8 = CONCAT44(fVar23 - fVar4,fVar20);
                    }
                    else {
                      (**(code **)(*local_f0 + 0x28))
                                (local_f0,CONCAT44(fVar22,(float)(local_154 + -2)));
                      (**(code **)(*local_f0 + 0x50))(local_f0,CONCAT44(fVar22,(float)(iVar7 + 2)));
                      iVar7 = local_150;
                      (**(code **)(*local_f0 + 0x50))
                                (local_f0,CONCAT44(fVar23,(float)(local_150 + 2)));
                      uVar8 = CONCAT44(fVar23,(float)(iVar7 + -2));
                    }
                    (**(code **)(*local_f0 + 0x50))(local_f0,uVar8);
                    (**(code **)(*local_f0 + 0x40))(local_f0,1);
                    (**(code **)(*local_f0 + 0x48))();
                    plVar15 = *(longlong **)(*(longlong *)(param_1 + 0x28) + 8);
                    (**(code **)(*plVar15 + 0xb8))
                              (plVar15,local_e8,*(undefined8 *)(lVar18 + 0x28),0);
                    (**(code **)(*local_f0 + 0x10))();
                    local_f0 = (longlong *)0x0;
                  }
                  (**(code **)(*local_e8 + 0x10))();
                  local_e8 = (longlong *)0x0;
                }
              }
              uVar8 = *(undefined8 *)(param_1 + 0x28);
              dVar21 = (double)((pfVar14[2] * fVar5) / fVar6);
              FUN_1402a8ee4((dVar3 - dVar21) * (double)param_2[10] + (double)param_2[8] * dVar21);
              uVar9 = FUN_140105020(local_100);
              dVar21 = (double)((pfVar14[0xb] * fVar5) / fVar6);
              FUN_1402a8ee4((dVar3 - dVar21) * (double)param_2[10] + (double)param_2[8] * dVar21);
              uVar11 = FUN_140105020(local_f8);
              local_160 = 0;
              local_168 = fVar4;
              FUN_140106710(uVar8,uVar11,uVar9,lVar18);
              piVar12 = local_130;
              param_1 = local_138;
            }
            else {
              local_158 = '\0';
            }
            piVar17 = piVar17 + 9;
            pfVar14 = local_140;
            cVar13 = local_158;
          } while (piVar17 != piVar12);
          plVar15 = local_128;
        }
        if (lVar18 == *(longlong *)(param_1 + 0x1d0)) {
          FUN_140106ed8(lVar18);
        }
      }
LAB_140016d78:
      plVar16 = plVar16 + 2;
    } while (plVar16 != plVar15);
  }
  return;
}


=== FUN_140015130 140015130

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_140015130(longlong param_1,int *param_2,longlong param_3,longlong *param_4)

{
  float fVar1;
  float fVar2;
  double dVar3;
  int iVar4;
  longlong lVar5;
  char cVar6;
  bool bVar7;
  int iVar8;
  longlong *plVar9;
  int iVar10;
  int iVar11;
  float fVar12;
  double dVar13;
  float fVar14;
  float fVar15;
  float fVar16;
  float fVar17;
  float fVar18;
  float fVar19;
  undefined1 auStack_158 [32];
  undefined8 local_138;
  int local_128;
  int local_124;
  int local_120;
  longlong local_118;
  longlong *local_110;
  longlong *local_108;
  longlong *local_100;
  ulonglong local_f8;
  
  dVar3 = DAT_140398678;
  fVar2 = DAT_14039860c;
  fVar1 = DAT_1403985ec;
  local_f8 = DAT_1403f19c0 ^ (ulonglong)auStack_158;
  if (param_4 == (longlong *)0x0) {
    param_4 = (longlong *)(*(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180) + 0x328);
  }
  plVar9 = (longlong *)param_4[1];
  param_4 = (longlong *)*param_4;
  if (param_4 != plVar9) {
    fVar17 = DAT_1403987a8;
    fVar12 = DAT_140398798;
    fVar14 = DAT_140398640;
    fVar18 = DAT_140398764;
    fVar19 = DAT_1403987b0;
    local_118 = param_3;
    local_110 = plVar9;
    do {
      cVar6 = '\0';
      if (*(int *)(*param_4 + 0x24) != 7) {
        FUN_140015130(param_1,param_2,local_118,*param_4 + 0x58);
      }
      lVar5 = *param_4;
      if (*(int *)(lVar5 + 0x24) != 7) goto LAB_1400159ea;
      iVar11 = *(int *)(lVar5 + 0x4c);
      if ((iVar11 < param_2[0xc]) || (param_2[0xd] < iVar11)) goto LAB_1400159ea;
      if ((*(int *)(lVar5 + 0x50) != **(int **)(*(longlong *)(param_1 + 8) + 0x130)) ||
         (*(char *)(local_118 + 7) == '\0')) {
        cVar6 = '\x01';
      }
      if (cVar6 == *(char *)(param_1 + 0x2c8)) goto LAB_1400159ea;
      dVar13 = (double)(iVar11 - param_2[0xc]) / (double)param_2[0xe];
      dVar13 = (double)FUN_1402a8ee4((double)param_2[3] * (dVar3 - dVar13) +
                                     (double)param_2[1] * dVar13);
      local_128 = (int)dVar13;
      iVar11 = *(int *)(*param_4 + 0x3c);
      local_100 = (longlong *)0x0;
      local_108 = (longlong *)0x0;
      dVar13 = (double)(((float)iVar11 * fVar2 + (float)*(int *)(*param_4 + 0x38)) * fVar1);
      iVar10 = iVar11;
      if (iVar11 < 1) {
        iVar10 = 0;
      }
      iVar4 = 0x10;
      if (iVar10 < 0x10) {
        iVar4 = iVar10;
      }
      iVar10 = (int)((dVar3 - dVar13) * (double)*param_2 + (double)param_2[2] * dVar13);
      local_120 = (int)((float)((param_2[2] - *param_2) * iVar11) * fVar1 *
                       (float)(&DAT_140348d60)[iVar4]);
      iVar11 = iVar10 - local_120 / 2;
      local_124 = local_120 / 2 + iVar10;
      lVar5 = FUN_140105a08();
      FUN_140106aec(lVar5,0,0);
      (**(code **)(**(longlong **)(lVar5 + 0x18) + 0x50))(*(longlong **)(lVar5 + 0x18),&local_100);
      if (local_100 == (longlong *)0x0) goto LAB_1400159ea;
      (**(code **)(*local_100 + 0x88))(local_100,&local_108);
      if (local_108 == (longlong *)0x0) {
        (**(code **)(*local_100 + 0x10))();
        local_100 = (longlong *)0x0;
        goto LAB_1400159ea;
      }
      lVar5 = *param_4;
      iVar4 = *(int *)(lVar5 + 0x2c);
      if (8 < iVar4 - 2U) {
switchD_140015451_caseD_4:
        goto LAB_140015915;
      }
      switch(iVar4) {
      case 2:
        fVar16 = (float)local_128;
        (**(code **)(*local_108 + 0x28))(local_108,CONCAT44(fVar16 - fVar18,(float)iVar11),0);
        (**(code **)(*local_108 + 0x50))(local_108,CONCAT44(fVar16 - fVar12,(float)iVar11));
        (**(code **)(*local_108 + 0x50))(local_108,CONCAT44(fVar16 - DAT_1403987b0,(float)iVar10));
        fVar14 = (float)local_124;
        (**(code **)(*local_108 + 0x50))(local_108,CONCAT44(fVar16 - fVar12,fVar14));
        (**(code **)(*local_108 + 0x50))(local_108,CONCAT44(fVar16 - fVar18,fVar14));
        fVar16 = fVar16 - _DAT_140398784;
        break;
      case 3:
        fVar16 = (float)local_128;
        (**(code **)(*local_108 + 0x28))(local_108,CONCAT44(fVar16 - fVar19,(float)iVar11),0);
        fVar17 = fVar16 - _DAT_140398784;
        (**(code **)(*local_108 + 0x50))(local_108,CONCAT44(fVar17,(float)iVar11));
        (**(code **)(*local_108 + 0x50))(local_108,CONCAT44(fVar16 - DAT_140398764,(float)iVar10));
        fVar14 = (float)local_124;
        (**(code **)(*local_108 + 0x50))(local_108,CONCAT44(fVar17,fVar14));
        (**(code **)(*local_108 + 0x50))(local_108,CONCAT44(fVar16 - fVar19,fVar14));
        fVar16 = fVar16 - fVar12;
        break;
      default:
        goto switchD_140015451_caseD_4;
      case 7:
      case 8:
        iVar8 = 1;
        if (iVar4 == 7) {
          iVar8 = -1;
        }
        fVar14 = (float)*(int *)(lVar5 + 0x3c) * fVar14;
        fVar19 = (float)local_128;
        fVar12 = (float)((int)(local_120 + (local_120 >> 0x1f & 7U)) >> 3);
        if (fVar12 <= fVar14) {
          fVar14 = fVar12;
        }
        fVar17 = (float)(iVar8 * 0x12) / fVar17;
        (**(code **)(*local_108 + 0x28))(local_108,CONCAT44(fVar19 - fVar18,(float)iVar11),0);
        fVar15 = fVar17 * _DAT_140398790;
        fVar16 = fVar19 - DAT_140398798;
        (**(code **)(*local_108 + 0x50))(local_108,CONCAT44(fVar16,fVar15 + (float)iVar11));
        (**(code **)(*local_108 + 0x50))
                  (local_108,
                   CONCAT44(fVar19 - DAT_1403987b0,
                            (float)((int)(fVar14 * (float)iVar8) + iVar8 * 0x12 + iVar10)));
        fVar12 = (float)local_124;
        (**(code **)(*local_108 + 0x50))(local_108,CONCAT44(fVar16,fVar15 + fVar12));
        (**(code **)(*local_108 + 0x50))(local_108,CONCAT44(fVar19 - fVar18,fVar12));
        (**(code **)(*local_108 + 0x50))
                  (local_108,
                   CONCAT44(fVar19 - _DAT_140398784,
                            (float)((int)(fVar14 * (float)iVar8) + iVar10) + fVar17 * DAT_14039876c)
                  );
        goto LAB_140015787;
      case 9:
      case 10:
        iVar8 = 0x12;
        if (iVar4 == 10) {
          iVar8 = -0x12;
        }
        fVar14 = (float)*(int *)(lVar5 + 0x3c) * fVar14;
        fVar18 = (float)local_128;
        fVar12 = (float)((int)(local_120 + (local_120 >> 0x1f & 7U)) >> 3);
        if (fVar12 <= fVar14) {
          fVar14 = fVar12;
        }
        (**(code **)(*local_108 + 0x28))
                  (local_108,CONCAT44(fVar18 - fVar19,(float)(iVar8 + iVar11)),0);
        fVar12 = ((float)iVar8 / fVar17) * DAT_14039876c;
        fVar16 = fVar18 - _DAT_140398784;
        (**(code **)(*local_108 + 0x50))(local_108,CONCAT44(fVar16,(float)iVar11 + fVar12));
        iVar11 = -1;
        if (iVar4 == 10) {
          iVar11 = 1;
        }
        fVar14 = (float)((int)((float)iVar11 * fVar14) + iVar10);
        (**(code **)(*local_108 + 0x50))(local_108,CONCAT44(fVar18 - DAT_140398764,fVar14));
        iVar11 = local_124;
        (**(code **)(*local_108 + 0x50))(local_108,CONCAT44(fVar16,(float)local_124 + fVar12));
        (**(code **)(*local_108 + 0x50))
                  (local_108,CONCAT44(fVar18 - fVar19,(float)(iVar8 + iVar11)));
        (**(code **)(*local_108 + 0x50))
                  (local_108,
                   CONCAT44(fVar18 - DAT_140398798,((float)iVar8 / fVar17) * _DAT_140398790 + fVar14
                           ));
LAB_140015787:
        (**(code **)(*local_108 + 0x40))(local_108,1);
        fVar12 = DAT_140398798;
        goto LAB_14001553b;
      }
      (**(code **)(*local_108 + 0x50))(local_108,CONCAT44(fVar16,(float)iVar10));
      (**(code **)(*local_108 + 0x40))(local_108,1);
LAB_14001553b:
      fVar17 = DAT_1403987a8;
      fVar14 = DAT_140398640;
      fVar18 = DAT_140398764;
      fVar19 = DAT_1403987b0;
LAB_140015915:
      (**(code **)(*local_108 + 0x48))(local_108);
      plVar9 = *(longlong **)(*(longlong *)(param_1 + 0x28) + 8);
      iVar11 = *(int *)(*param_4 + 0x2c);
      if ((iVar11 == 3) || (iVar11 - 9U < 2)) {
        bVar7 = true;
      }
      else {
        bVar7 = false;
      }
      if (bVar7 == (*(int *)(*param_4 + 0x30) == 1)) {
        lVar5 = *(longlong *)(param_1 + 0x1a8);
      }
      else {
        lVar5 = *(longlong *)(param_1 + 0x1b0);
      }
      (**(code **)(*plVar9 + 0xb8))(plVar9,local_100,*(undefined8 *)(lVar5 + 0x28),0);
      local_138 = 0;
      plVar9 = *(longlong **)(*(longlong *)(param_1 + 0x28) + 8);
      (**(code **)(*plVar9 + 0xb0))
                (plVar9,local_100,*(undefined8 *)(*(longlong *)(param_1 + 0x1b8) + 0x28));
      (**(code **)(*local_108 + 0x10))();
      plVar9 = local_110;
      local_108 = (longlong *)0x0;
      (**(code **)(*local_100 + 0x10))();
      local_100 = (longlong *)0x0;
LAB_1400159ea:
      param_4 = param_4 + 2;
    } while (param_4 != plVar9);
  }
  return;
}


=== FUN_140014f90 140014f90

void FUN_140014f90(longlong param_1,longlong param_2,longlong param_3)

{
  int iVar1;
  longlong lVar2;
  longlong *plVar3;
  longlong *plVar4;
  char cVar5;
  longlong *plVar6;
  int iVar7;
  longlong *plVar8;
  
  iVar7 = 0x10;
  do {
    lVar2 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180);
    plVar3 = *(longlong **)(lVar2 + 0x330);
    for (plVar8 = *(longlong **)(lVar2 + 0x328); plVar8 != plVar3; plVar8 = plVar8 + 2) {
      lVar2 = *plVar8;
      if ((((*(int *)(lVar2 + 0x3c) == iVar7) && (*(int *)(lVar2 + 0x24) - 5U < 2)) &&
          (*(int *)(lVar2 + 0x4c) <= *(int *)(param_2 + 0x34))) &&
         (*(int *)(param_2 + 0x30) <=
          *(int *)(*(longlong *)(*(longlong *)(lVar2 + 0x60) + -0x10) + 0x4c))) {
        if (*(int *)(param_2 + 0x30) <= *(int *)(lVar2 + 0x4c)) {
          if ((*(int *)(lVar2 + 0x50) == **(int **)(*(longlong *)(param_1 + 8) + 0x130)) &&
             (*(char *)(*(int *)(lVar2 + 0x24) + param_3) != '\0')) {
            cVar5 = '\x01';
          }
          else {
            cVar5 = '\0';
          }
          if (cVar5 == *(char *)(param_1 + 0x2c8)) {
            FUN_1400189a0(param_1,param_2);
          }
        }
        plVar4 = *(longlong **)(*plVar8 + 0x60);
        for (plVar6 = *(longlong **)(*plVar8 + 0x58); plVar6 != plVar4; plVar6 = plVar6 + 2) {
          iVar1 = *(int *)(*plVar6 + 0x4c);
          if ((*(int *)(param_2 + 0x30) <= iVar1) && (iVar1 <= *(int *)(param_2 + 0x34))) {
            if ((*(int *)(*plVar6 + 0x50) == **(int **)(*(longlong *)(param_1 + 8) + 0x130)) &&
               (*(char *)(*(int *)(*plVar8 + 0x24) + param_3) != '\0')) {
              cVar5 = '\x01';
            }
            else {
              cVar5 = '\0';
            }
            if (cVar5 == *(char *)(param_1 + 0x2c8)) {
              FUN_1400189a0(param_1,param_2);
            }
          }
        }
      }
    }
    iVar7 = iVar7 + -1;
  } while (0 < iVar7);
  return;
}


=== FUN_1400135e0 1400135e0

void FUN_1400135e0(longlong param_1,longlong param_2,longlong param_3)

{
  longlong lVar1;
  longlong *plVar2;
  undefined8 uVar3;
  undefined8 uVar4;
  undefined4 uVar5;
  double dVar6;
  undefined8 uVar7;
  undefined8 uVar8;
  char cVar9;
  longlong *plVar10;
  int iVar11;
  double dVar12;
  undefined1 local_res8 [8];
  undefined1 local_res20 [8];
  
  iVar11 = 0x10;
  do {
    lVar1 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180);
    plVar2 = *(longlong **)(lVar1 + 0x330);
    uVar5 = DAT_140398620;
    dVar6 = DAT_140398678;
    for (plVar10 = *(longlong **)(lVar1 + 0x328); DAT_140398620 = uVar5, DAT_140398678 = dVar6,
        plVar10 != plVar2; plVar10 = plVar10 + 2) {
      lVar1 = *plVar10;
      if ((((*(int *)(lVar1 + 0x3c) == iVar11) &&
           (*(int *)(param_2 + 0x30) <= *(int *)(lVar1 + 0x4c))) &&
          (*(int *)(lVar1 + 0x4c) <= *(int *)(param_2 + 0x34))) && (*(int *)(lVar1 + 0x24) - 1U < 4)
         ) {
        if ((*(int *)(lVar1 + 0x50) == **(int **)(*(longlong *)(param_1 + 8) + 0x130)) &&
           (*(char *)(*(int *)(lVar1 + 0x24) + param_3) != '\0')) {
          cVar9 = '\0';
        }
        else {
          cVar9 = '\x01';
        }
        if (cVar9 != *(char *)(param_1 + 0x2c8)) {
          FUN_1400189a0(param_1,param_2,lVar1);
        }
      }
      uVar5 = DAT_140398620;
      dVar6 = DAT_140398678;
    }
    iVar11 = iVar11 + -1;
  } while (0 < iVar11);
  lVar1 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180);
  plVar2 = *(longlong **)(lVar1 + 0x330);
  for (plVar10 = *(longlong **)(lVar1 + 0x328); plVar10 != plVar2; plVar10 = plVar10 + 2) {
    iVar11 = *(int *)(*plVar10 + 0x4c);
    if (((*(int *)(param_2 + 0x30) <= iVar11) && (iVar11 <= *(int *)(param_2 + 0x34))) &&
       (*(int *)(*plVar10 + 0x24) == 0xb)) {
      dVar12 = (double)(iVar11 - *(int *)(param_2 + 0x30)) / (double)*(int *)(param_2 + 0x38);
      FUN_1402a8ee4((double)*(int *)(param_2 + 0xc) * (dVar6 - dVar12) +
                    (double)*(int *)(param_2 + 4) * dVar12);
      uVar3 = *(undefined8 *)(param_1 + 0x28);
      uVar4 = *(undefined8 *)(param_1 + 0x120);
      uVar7 = FUN_140105020(local_res8);
      uVar8 = FUN_140105020(local_res20);
      FUN_140106710(uVar3,uVar8,uVar7,uVar4,uVar5,0);
    }
  }
  return;
}


=== FUN_140016e10 140016e10

void FUN_140016e10(longlong param_1,longlong param_2,longlong param_3,undefined8 *param_4)

{
  int iVar1;
  longlong *plVar2;
  longlong lVar3;
  longlong *plVar4;
  char cVar5;
  longlong *plVar6;
  longlong *plVar7;
  
  if (param_4 == (undefined8 *)0x0) {
    param_4 = (undefined8 *)(*(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180) + 0x328);
  }
  plVar2 = (longlong *)param_4[1];
  for (plVar7 = (longlong *)*param_4; plVar7 != plVar2; plVar7 = plVar7 + 2) {
    lVar3 = *plVar7;
    if ((*(int *)(lVar3 + 0x24) != 8) || (*(int *)(lVar3 + 0x28) != 1)) {
      FUN_140016e10(param_1,param_2,param_3,lVar3 + 0x58);
    }
    lVar3 = *plVar7;
    if ((((*(int *)(lVar3 + 0x24) == 8) && (*(int *)(lVar3 + 0x28) == 1)) &&
        (*(int *)(lVar3 + 0x4c) <= *(int *)(param_2 + 0x34))) &&
       (*(int *)(param_2 + 0x30) <=
        *(int *)(*(longlong *)(*(longlong *)(lVar3 + 0x60) + -0x10) + 0x4c))) {
      plVar4 = *(longlong **)(lVar3 + 0x60);
      for (plVar6 = *(longlong **)(lVar3 + 0x58); plVar6 != plVar4; plVar6 = plVar6 + 2) {
        iVar1 = *(int *)(*plVar6 + 0x4c);
        if ((*(int *)(param_2 + 0x30) <= iVar1) && (iVar1 <= *(int *)(param_2 + 0x34))) {
          if ((*(int *)(*plVar6 + 0x50) == **(int **)(*(longlong *)(param_1 + 8) + 0x130)) &&
             (*(char *)(*(int *)(*plVar7 + 0x24) + param_3) != '\0')) {
            cVar5 = '\x01';
          }
          else {
            cVar5 = '\0';
          }
          if (cVar5 == *(char *)(param_1 + 0x2c8)) {
            FUN_1400191e0(param_1,param_2);
          }
        }
      }
    }
  }
  return;
}


=== FUN_140016f50 140016f50

void FUN_140016f50(longlong param_1,longlong param_2,longlong param_3,undefined8 *param_4)

{
  int iVar1;
  longlong *plVar2;
  longlong lVar3;
  longlong *plVar4;
  char cVar5;
  longlong *plVar6;
  longlong *plVar7;
  
  if (param_4 == (undefined8 *)0x0) {
    param_4 = (undefined8 *)(*(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180) + 0x328);
  }
  plVar2 = (longlong *)param_4[1];
  for (plVar7 = (longlong *)*param_4; plVar7 != plVar2; plVar7 = plVar7 + 2) {
    lVar3 = *plVar7;
    if ((*(int *)(lVar3 + 0x24) != 9) || (*(int *)(lVar3 + 0x28) != 1)) {
      FUN_140016f50(param_1,param_2,param_3,lVar3 + 0x58);
    }
    lVar3 = *plVar7;
    if ((((*(int *)(lVar3 + 0x24) == 9) && (*(int *)(lVar3 + 0x28) == 1)) &&
        (*(int *)(lVar3 + 0x4c) <= *(int *)(param_2 + 0x34))) &&
       (*(int *)(param_2 + 0x30) <=
        *(int *)(*(longlong *)(*(longlong *)(lVar3 + 0x60) + -0x10) + 0x4c))) {
      if ((*(int *)(lVar3 + 0x50) == **(int **)(*(longlong *)(param_1 + 8) + 0x130)) &&
         (*(char *)(param_3 + 9) != '\0')) {
        cVar5 = '\x01';
      }
      else {
        cVar5 = '\0';
      }
      if (cVar5 == *(char *)(param_1 + 0x2c8)) {
        FUN_140019920(param_1,param_2);
      }
      plVar4 = *(longlong **)(*plVar7 + 0x60);
      for (plVar6 = *(longlong **)(*plVar7 + 0x58); plVar6 != plVar4; plVar6 = plVar6 + 2) {
        iVar1 = *(int *)(*plVar6 + 0x4c);
        if ((*(int *)(param_2 + 0x30) <= iVar1) && (iVar1 <= *(int *)(param_2 + 0x34))) {
          if ((*(int *)(*plVar6 + 0x50) == **(int **)(*(longlong *)(param_1 + 8) + 0x130)) &&
             (*(char *)(*(int *)(*plVar7 + 0x24) + param_3) != '\0')) {
            cVar5 = '\x01';
          }
          else {
            cVar5 = '\0';
          }
          if (cVar5 == *(char *)(param_1 + 0x2c8)) {
            FUN_1400191e0(param_1,param_2);
            FUN_140019920(param_1,param_2,*plVar6);
          }
        }
      }
    }
  }
  return;
}


=== FUN_1400170f0 1400170f0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400170f0(longlong param_1,longlong param_2,longlong param_3)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  int iVar4;
  longlong lVar5;
  longlong lVar6;
  longlong *plVar7;
  char cVar8;
  longlong lVar9;
  longlong *plVar10;
  longlong *plVar11;
  longlong *plVar12;
  longlong lVar13;
  int iVar14;
  undefined1 auStack_108 [32];
  float local_e8;
  longlong local_d8;
  longlong *local_d0;
  longlong local_c8;
  longlong lStack_c0;
  longlong local_b8;
  longlong lStack_b0;
  longlong *local_a8;
  longlong local_a0;
  longlong local_98;
  longlong *plStack_90;
  undefined8 local_88;
  undefined8 uStack_80;
  longlong local_78;
  longlong *plStack_70;
  ulonglong local_68;
  
  local_68 = DAT_1403f19c0 ^ (ulonglong)auStack_108;
  lVar13 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180);
  plVar12 = *(longlong **)(lVar13 + 0x328);
  plVar7 = *(longlong **)(lVar13 + 0x330);
  if (plVar12 != plVar7) {
    local_d8 = param_3;
    local_d0 = plVar7;
    local_a0 = param_2;
    do {
      lVar13 = *plVar12;
      if ((*(int *)(lVar13 + 0x24) == 10) && (*(int *)(lVar13 + 0x28) == 1)) {
        if ((*(int *)(lVar13 + 0x4c) <= *(int *)(param_2 + 0x34)) &&
           (*(int *)(param_2 + 0x30) <=
            *(int *)(*(longlong *)(*(longlong *)(lVar13 + 0x60) + -0x10) + 0x4c))) {
          if (plVar12[1] != 0) {
            LOCK();
            piVar1 = (int *)(plVar12[1] + 8);
            *piVar1 = *piVar1 + 1;
            UNLOCK();
          }
          lVar13 = *plVar12;
          plVar7 = (longlong *)plVar12[1];
          if ((*(int *)(lVar13 + 0x50) == **(int **)(*(longlong *)(param_1 + 8) + 0x130)) &&
             (*(char *)(*(int *)(lVar13 + 0x24) + param_3) != '\0')) {
            cVar8 = '\x01';
          }
          else {
            cVar8 = '\0';
          }
          local_78 = lVar13;
          plStack_70 = plVar7;
          if (cVar8 == *(char *)(param_1 + 0x2c8)) {
            local_c8 = 0;
            lStack_c0 = 0;
            if (plVar7 != (longlong *)0x0) {
              LOCK();
              *(int *)(plVar7 + 1) = (int)plVar7[1] + 1;
              UNLOCK();
            }
            local_b8 = *plVar12;
            lStack_b0 = plVar12[1];
            local_e8 = 0.0;
            FUN_140019440(param_1,param_2,&local_b8,&local_c8);
            FUN_140019920(param_1,param_2,*plVar12);
            param_3 = local_d8;
          }
          lVar9 = *plVar12;
          iVar14 = *(int *)(lVar9 + 0x4c) + *(int *)(lVar9 + 0x44);
          plVar10 = *(longlong **)(lVar9 + 0x58);
          local_a8 = *(longlong **)(lVar9 + 0x60);
          plVar11 = plVar7;
          if (plVar10 != local_a8) {
            do {
              plVar7 = plStack_70;
              lVar5 = local_78;
              lVar9 = *plVar12;
              if (((*(int *)(lVar9 + 0x44) != 0) && (*(int *)(lVar9 + 0x44) < 0x7fffffff)) &&
                 (lVar6 = *plVar10, iVar14 <= *(int *)(lVar6 + 0x4c))) {
                do {
                  iVar3 = *(int *)(lVar6 + 0x4c);
                  iVar4 = *(int *)(lVar13 + 0x4c);
                  if ((*(int *)(lVar13 + 0x50) == **(int **)(*(longlong *)(param_1 + 8) + 0x130)) &&
                     (*(char *)(*(int *)(lVar9 + 0x24) + param_3) != '\0')) {
                    cVar8 = '\x01';
                  }
                  else {
                    cVar8 = '\0';
                  }
                  if (cVar8 == *(char *)(param_1 + 0x2c8)) {
                    if (plVar10[1] != 0) {
                      LOCK();
                      piVar1 = (int *)(plVar10[1] + 8);
                      *piVar1 = *piVar1 + 1;
                      UNLOCK();
                    }
                    local_c8 = *plVar10;
                    lStack_c0 = plVar10[1];
                    if (plVar11 != (longlong *)0x0) {
                      LOCK();
                      *(int *)(plVar11 + 1) = (int)plVar11[1] + 1;
                      UNLOCK();
                    }
                    local_98 = lVar5;
                    plStack_90 = plVar7;
                    local_e8 = ((float)iVar14 - (float)iVar4) / ((float)iVar3 - (float)iVar4);
                    FUN_140019440(param_1,param_2,&local_98,&local_c8);
                  }
                  lVar9 = *plVar12;
                  iVar14 = iVar14 + *(int *)(lVar9 + 0x44);
                  lVar6 = *plVar10;
                  param_3 = local_d8;
                } while (iVar14 <= *(int *)(lVar6 + 0x4c));
              }
              if ((*(int *)(*plVar10 + 0x50) == **(int **)(*(longlong *)(param_1 + 8) + 0x130)) &&
                 (*(char *)(*(int *)(lVar9 + 0x24) + local_d8) != '\0')) {
                cVar8 = '\x01';
              }
              else {
                cVar8 = '\0';
              }
              if (cVar8 == *(char *)(param_1 + 0x2c8)) {
                local_88 = 0;
                uStack_80 = 0;
                if (plVar10[1] != 0) {
                  LOCK();
                  piVar1 = (int *)(plVar10[1] + 8);
                  *piVar1 = *piVar1 + 1;
                  UNLOCK();
                }
                local_c8 = *plVar10;
                lStack_c0 = plVar10[1];
                local_e8 = 0.0;
                FUN_140019440(param_1,param_2,&local_c8,&local_88);
                FUN_140019920(param_1,param_2,*plVar10);
              }
              if (plVar10[1] != 0) {
                LOCK();
                piVar1 = (int *)(plVar10[1] + 8);
                *piVar1 = *piVar1 + 1;
                UNLOCK();
              }
              lVar13 = *plVar10;
              plVar7 = (longlong *)plVar10[1];
              local_78 = lVar13;
              plStack_70 = plVar7;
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
                  iVar3 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar3 == 1) {
                    (**(code **)(*plVar11 + 8))(plVar11);
                  }
                }
              }
              plVar10 = plVar10 + 2;
              plVar11 = plVar7;
              param_2 = local_a0;
              param_3 = local_d8;
            } while (plVar10 != local_a8);
          }
          if (plVar7 != (longlong *)0x0) {
            LOCK();
            plVar10 = plVar7 + 1;
            lVar13 = *plVar10;
            *(int *)plVar10 = (int)*plVar10 + -1;
            UNLOCK();
            if ((int)lVar13 == 1) {
              (**(code **)*plVar7)(plVar7);
              LOCK();
              piVar1 = (int *)((longlong)plVar7 + 0xc);
              iVar14 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar14 == 1) {
                (**(code **)(*plVar7 + 8))(plVar7);
              }
            }
          }
          param_3 = local_d8;
        }
        plVar7 = local_d0;
      }
      plVar12 = plVar12 + 2;
    } while (plVar12 != plVar7);
  }
  return;
}


=== FUN_140017ca0 140017ca0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140017ca0(longlong param_1,int *param_2)

{
  int *piVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  undefined8 uVar5;
  undefined8 uVar6;
  code *pcVar7;
  float fVar8;
  double dVar9;
  float fVar10;
  uint uVar11;
  ulonglong uVar12;
  longlong *plVar13;
  undefined8 uVar14;
  undefined2 *puVar15;
  undefined8 ****ppppuVar16;
  LPCWSTR lpString;
  longlong lVar17;
  longlong *plVar18;
  double dVar19;
  undefined1 auStack_128 [32];
  ulonglong local_108;
  undefined4 local_100;
  longlong local_f8;
  longlong local_f0;
  longlong *local_e8;
  undefined1 local_e0 [8];
  undefined1 local_d8 [8];
  undefined1 local_d0 [8];
  undefined1 local_c8 [8];
  undefined8 local_c0;
  undefined8 uStack_b8;
  undefined8 local_b0;
  longlong *plStack_a8;
  undefined8 ****local_a0;
  undefined8 uStack_98;
  longlong local_90;
  ulonglong local_88;
  ulonglong local_80;
  
  fVar10 = DAT_14039875c;
  dVar9 = DAT_140398678;
  fVar8 = DAT_1403985ec;
  local_80 = DAT_1403f19c0 ^ (ulonglong)auStack_128;
  lVar17 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180);
  plVar18 = *(longlong **)(lVar17 + 0x328);
  local_e8 = *(longlong **)(lVar17 + 0x330);
  if (plVar18 != local_e8) {
    do {
      iVar2 = *(int *)(*plVar18 + 0x4c);
      iVar3 = param_2[0xc];
      if ((iVar3 <= iVar2) && (iVar2 <= param_2[0xd])) {
        iVar4 = *(int *)(*plVar18 + 0x24);
        if (iVar4 == 2) {
          dVar19 = (double)(iVar2 - iVar3) / (double)param_2[0xe];
          FUN_1402a8ee4((dVar9 - dVar19) * (double)param_2[3] + (double)param_2[1] * dVar19);
          switch(*(undefined4 *)(*plVar18 + 0x2c)) {
          case 3:
            puVar15 = &DAT_140348d04;
            break;
          case 4:
            puVar15 = &DAT_140348cbc;
            break;
          case 5:
            puVar15 = &DAT_140348cd0;
            break;
          case 6:
            puVar15 = &DAT_140348cd4;
            break;
          default:
            puVar15 = &DAT_140348ce8;
            break;
          case 0xb:
            puVar15 = &DAT_140348cc0;
            break;
          case 0xc:
            puVar15 = &DAT_140348cc8;
            break;
          case 0xd:
            puVar15 = &DAT_140348cd8;
            break;
          case 0xe:
            puVar15 = &DAT_140348ce0;
          }
          local_a0 = (undefined8 ****)0x0;
          uStack_98 = 0;
          local_90 = 0;
          local_88 = 0;
          lVar17 = -1;
          do {
            lVar17 = lVar17 + 1;
          } while (puVar15[lVar17] != 0);
          FUN_140003b50(&local_a0);
          local_c0 = 0;
          uStack_b8 = 0;
          local_b0 = 0;
          plStack_a8 = (longlong *)0x0;
          uVar12 = FUN_140105020(local_e0);
          uVar5 = *(undefined8 *)(param_1 + 200);
          ppppuVar16 = &local_a0;
          if (7 < local_88) {
            ppppuVar16 = local_a0;
          }
          plVar13 = (longlong *)FUN_140101490();
          if (plVar13 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
            FUN_140005e10(0x80004005);
          }
          local_f8 = (**(code **)(*plVar13 + 0x18))(plVar13);
          local_f8 = local_f8 + 0x18;
          if (ppppuVar16 == (undefined8 ****)0x0) {
            lVar17 = 0;
LAB_140017ee0:
            FUN_140005a10(&local_f8,ppppuVar16,lVar17);
          }
          else {
            if ((undefined8 ****)0xffff < ppppuVar16) {
              lVar17 = -1;
              do {
                lVar17 = lVar17 + 1;
              } while (*(short *)((longlong)ppppuVar16 + lVar17 * 2) != 0);
              goto LAB_140017ee0;
            }
            FUN_140005890(&local_f8,(ulonglong)ppppuVar16 & 0xffff);
          }
          local_100 = 1;
          local_108 = uVar12;
          FUN_14010530c(&local_c0,*(undefined8 *)(param_1 + 0x28),&local_f8,uVar5);
          LOCK();
          piVar1 = (int *)(local_f8 + -8);
          iVar2 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar2 < 2) {
            (**(code **)(**(longlong **)(local_f8 + -0x18) + 8))();
          }
          (**(code **)(*plStack_a8 + 0x18))(plStack_a8,0);
          (**(code **)(*plStack_a8 + 0x100))(plStack_a8,700,local_90 << 0x20);
          uVar5 = *(undefined8 *)(param_1 + 0x28);
          uVar6 = *(undefined8 *)(param_1 + 0x120);
          dVar19 = (double)((float)*(int *)(*plVar18 + 0x38) * fVar8);
          uVar14 = FUN_140105020(local_d8,(float)((dVar9 - dVar19) * (double)*param_2 +
                                                 (double)param_2[2] * dVar19) + fVar10);
          local_108 = local_108 & 0xffffffff00000000;
          FUN_14010686c(uVar5,uVar14,&local_c0,uVar6);
          FUN_140105664(&local_c0);
          FUN_140002a40(&local_a0);
        }
        else if (iVar4 == 3) {
          dVar19 = (double)(iVar2 - iVar3) / (double)param_2[0xe];
          FUN_1402a8ee4((dVar9 - dVar19) * (double)param_2[3] + (double)param_2[1] * dVar19);
          lpString = (LPCWSTR)0x0;
          if (*(int *)(*plVar18 + 0x2c) == 5) {
            lpString = L"L";
          }
          else if (*(int *)(*plVar18 + 0x2c) == 6) {
            lpString = L"R";
          }
          if (lpString != (LPCWSTR)0x0) {
            local_c0 = 0;
            uStack_b8 = 0;
            local_b0 = 0;
            plStack_a8 = (longlong *)0x0;
            uVar12 = FUN_140105020(local_d0);
            uVar5 = *(undefined8 *)(param_1 + 200);
            plVar13 = (longlong *)FUN_140101490();
            if (plVar13 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
              FUN_140005e10(0x80004005);
            }
            local_f0 = (**(code **)(*plVar13 + 0x18))(plVar13);
            local_f0 = local_f0 + 0x18;
            if (lpString < (LPCWSTR)0x10000) {
              FUN_140005890(&local_f0,(ulonglong)lpString & 0xffff);
            }
            else {
              lVar17 = -1;
              do {
                lVar17 = lVar17 + 1;
              } while (lpString[lVar17] != L'\0');
              FUN_140005a10(&local_f0,lpString);
            }
            local_100 = 1;
            local_108 = uVar12;
            FUN_14010530c(&local_c0,*(undefined8 *)(param_1 + 0x28),&local_f0,uVar5);
            LOCK();
            piVar1 = (int *)(local_f0 + -8);
            iVar2 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar2 < 2) {
              (**(code **)(**(longlong **)(local_f0 + -0x18) + 8))();
            }
            (**(code **)(*plStack_a8 + 0x18))(plStack_a8,0);
            plVar13 = plStack_a8;
            pcVar7 = *(code **)(*plStack_a8 + 0x100);
            uVar11 = lstrlenW(lpString);
            (*pcVar7)(plVar13,700,(ulonglong)uVar11 << 0x20);
            uVar5 = *(undefined8 *)(param_1 + 0x28);
            uVar6 = *(undefined8 *)(param_1 + 0x120);
            dVar19 = (double)((float)*(int *)(*plVar18 + 0x38) * fVar8);
            uVar14 = FUN_140105020(local_c8,(float)((dVar9 - dVar19) * (double)*param_2 +
                                                   (double)param_2[2] * dVar19) + fVar10);
            local_108 = local_108 & 0xffffffff00000000;
            FUN_14010686c(uVar5,uVar14,&local_c0,uVar6);
            FUN_140105664(&local_c0);
          }
        }
      }
      plVar18 = plVar18 + 2;
    } while (plVar18 != local_e8);
  }
  return;
}


=== FUN_1400174d0 1400174d0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400174d0(longlong param_1,int *param_2)

{
  int iVar1;
  undefined8 uVar2;
  undefined8 uVar3;
  undefined8 uVar4;
  double dVar5;
  int iVar6;
  int iVar7;
  double dVar8;
  double dVar9;
  double dVar10;
  undefined1 auStack_88 [32];
  undefined8 local_68;
  undefined1 local_58 [16];
  float local_48;
  float local_44;
  float local_40;
  float local_3c;
  ulonglong local_38;
  
  dVar5 = DAT_140398678;
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_88;
  if (*(char *)(*(longlong *)(param_1 + 8) + 0x4c) != '\0') {
    dVar8 = (double)(*(int *)(*(longlong *)(param_1 + 8) + 0x54) - param_2[0xc]) /
            (double)param_2[0xe];
    dVar8 = (double)FUN_1402a8ee4((DAT_140398678 - dVar8) * (double)param_2[3] +
                                  (double)param_2[1] * dVar8);
    dVar9 = (double)(*(int *)(*(longlong *)(param_1 + 8) + 0x5c) - param_2[0xc]) /
            (double)param_2[0xe];
    dVar9 = (double)FUN_1402a8ee4((dVar5 - dVar9) * (double)param_2[3] + (double)param_2[1] * dVar9)
    ;
    iVar7 = *(int *)(*(longlong *)(param_1 + 8) + 0x50);
    iVar1 = *(int *)(*(longlong *)(param_1 + 8) + 0x58);
    iVar6 = iVar7;
    if (iVar1 <= iVar7) {
      iVar6 = iVar1;
    }
    if (iVar7 <= iVar1) {
      iVar7 = iVar1;
    }
    dVar10 = (double)((float)(iVar7 + 1) * DAT_1403985ec);
    local_44 = (float)(int)dVar9;
    local_48 = (float)(int)((dVar5 - (double)((float)iVar6 * DAT_1403985ec)) * (double)*param_2 +
                           (double)param_2[2] * (double)((float)iVar6 * DAT_1403985ec));
    uVar2 = *(undefined8 *)(param_1 + 0x28);
    local_3c = (float)(int)dVar8;
    uVar3 = *(undefined8 *)(param_1 + 0x2c0);
    uVar4 = *(undefined8 *)(param_1 + 0x100);
    local_40 = (float)(int)((dVar5 - dVar10) * (double)*param_2 + (double)param_2[2] * dVar10);
    FUN_140105030(local_58,&local_48);
    local_68 = uVar3;
    FUN_14010678c(uVar2,local_58,uVar4,DAT_140398620);
  }
  return;
}


=== FUN_1400176e0 1400176e0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400176e0(longlong param_1,int *param_2)

{
  float fVar1;
  float fVar2;
  undefined8 uVar3;
  undefined8 uVar4;
  double dVar5;
  double dVar6;
  double dVar7;
  float fVar8;
  undefined1 auStack_98 [32];
  undefined8 local_78;
  undefined1 local_68 [16];
  float local_58;
  float local_54;
  float local_50;
  float local_4c;
  ulonglong local_48;
  
  dVar5 = DAT_140398678;
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_98;
  if (*(char *)(*(longlong *)(param_1 + 8) + 0xd8) != '\0') {
    dVar6 = (double)(*(int *)(*(longlong *)(param_1 + 8) + 0xe0) - param_2[0xc]) /
            (double)param_2[0xe];
    dVar6 = (double)FUN_1402a8ee4((DAT_140398678 - dVar6) * (double)param_2[3] +
                                  (double)param_2[1] * dVar6);
    dVar7 = (double)(*(int *)(*(longlong *)(param_1 + 8) + 0xe8) - param_2[0xc]) /
            (double)param_2[0xe];
    dVar7 = (double)FUN_1402a8ee4((dVar5 - dVar7) * (double)param_2[3] + (double)param_2[1] * dVar7)
    ;
    fVar8 = *(float *)(*(longlong *)(param_1 + 8) + 0xdc);
    fVar1 = *(float *)(*(longlong *)(param_1 + 8) + 0xe4);
    fVar2 = fVar1;
    if (fVar8 < fVar1) {
      fVar2 = fVar8;
    }
    if (fVar8 <= fVar1) {
      fVar8 = fVar1;
    }
    uVar3 = *(undefined8 *)(param_1 + 0x110);
    local_58 = (float)(int)((dVar5 - (double)(fVar2 * DAT_1403985ec)) * (double)*param_2 +
                           (double)param_2[2] * (double)(fVar2 * DAT_1403985ec));
    local_54 = (float)(int)dVar7;
    uVar4 = *(undefined8 *)(param_1 + 0x28);
    local_4c = (float)(int)dVar6;
    local_50 = (float)(int)((dVar5 - (double)(fVar8 * DAT_1403985ec)) * (double)*param_2 +
                           (double)param_2[2] * (double)(fVar8 * DAT_1403985ec));
    FUN_140105030(local_68,&local_58);
    FUN_14010696c(uVar4,local_68,uVar3);
    uVar3 = *(undefined8 *)(param_1 + 0x28);
    uVar4 = *(undefined8 *)(param_1 + 0x108);
    FUN_140105030(local_68,&local_58);
    local_78 = 0;
    FUN_14010678c(uVar3,local_68,uVar4,DAT_140398620);
  }
  return;
}


=== FUN_140017930 140017930

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_140017930(longlong param_1,undefined8 param_2)

{
  int iVar1;
  longlong lVar2;
  undefined8 uVar3;
  undefined4 uVar4;
  undefined4 uVar5;
  BOOL BVar6;
  LONG LVar7;
  int iVar8;
  undefined8 uVar9;
  longlong lVar10;
  undefined1 auStackY_e8 [32];
  undefined1 local_b8 [16];
  undefined1 local_a8 [8];
  undefined8 local_a0;
  undefined8 uStack_98;
  RECT local_90;
  undefined1 local_80 [24];
  ulonglong local_68;
  
  uVar5 = DAT_1403986f0;
  uVar4 = DAT_140398620;
  local_68 = DAT_1403f19c0 ^ (ulonglong)auStackY_e8;
  lVar10 = *(longlong *)(param_1 + 8);
  if (*(longlong *)(lVar10 + 0xf0) != *(longlong *)(lVar10 + 0xf8)) {
    lVar2 = *(longlong *)(lVar10 + 0xf8);
    iVar8 = *(int *)(lVar10 + 0x20);
    iVar1 = *(int *)(lVar10 + 0x24);
    local_a0 = _DAT_1403989a0;
    uStack_98 = _UNK_1403989a8;
    for (lVar10 = *(longlong *)(lVar10 + 0xf0); lVar10 != lVar2; lVar10 = lVar10 + 0x10) {
      FUN_14000f570(param_1,&local_90,lVar10,param_2);
      BVar6 = IsRectEmpty(&local_90);
      if (BVar6 == 0) {
        LVar7 = (int)local_a0;
        if (local_90.left < (int)local_a0) {
          LVar7 = local_90.left;
        }
        if (local_90.top < local_a0._4_4_) {
          local_a0._4_4_ = local_90.top;
        }
        local_a0 = CONCAT44(local_a0._4_4_,LVar7);
        LVar7 = (int)uStack_98;
        if ((int)uStack_98 < local_90.right) {
          LVar7 = local_90.right;
        }
        if (uStack_98._4_4_ < local_90.bottom) {
          uStack_98._4_4_ = local_90.bottom;
        }
        uStack_98 = CONCAT44(uStack_98._4_4_,LVar7);
        if ((((-1 < local_90.left) && (-1 < (longlong)local_90._0_8_)) && (local_90.right <= iVar8))
           && (local_90.bottom <= iVar1)) {
          InflateRect(&local_90,2,2);
          uVar9 = FUN_140105020(local_a8,uVar5,uVar5);
          FUN_14010504c(local_b8,&local_90);
          FUN_14010510c(local_80,local_b8,uVar9);
          FUN_1401069c4(*(undefined8 *)(param_1 + 0x28),local_80,*(undefined8 *)(param_1 + 0x110));
          FUN_1401067fc(*(undefined8 *)(param_1 + 0x28),local_80,*(undefined8 *)(param_1 + 0x108),
                        uVar4);
        }
      }
    }
    uVar9 = *(undefined8 *)(param_1 + 0x28);
    uVar3 = *(undefined8 *)(param_1 + 0x278);
    FUN_14010504c(local_b8,&local_a0);
    FUN_14010678c(uVar9,local_b8,uVar3,uVar5);
    uVar9 = *(undefined8 *)(param_1 + 0x28);
    uVar3 = *(undefined8 *)(param_1 + 0x270);
    FUN_14010504c(local_b8,&local_a0);
    FUN_14010678c(uVar9,local_b8,uVar3,uVar4);
    if (((undefined8 *)**(longlong **)(param_1 + 8) == (undefined8 *)0x0) ||
       (iVar8 = (*(code *)**(undefined8 **)**(longlong **)(param_1 + 8))(), iVar8 != 0xe)) {
      iVar8 = ((int)uStack_98 + (int)local_a0) / 2;
      local_90.left = 0;
      local_90.top = 0;
      local_90.right = 0;
      local_90.bottom = 0;
      SetRect(&local_90,iVar8 + -4,local_a0._4_4_ + -4,iVar8 + 4,local_a0._4_4_ + 4);
      uVar9 = *(undefined8 *)(param_1 + 0x28);
      uVar3 = *(undefined8 *)(param_1 + 0x278);
      FUN_14010504c(local_b8,&local_90);
      FUN_14010678c(uVar9,local_b8,uVar3,uVar5);
      uVar9 = *(undefined8 *)(param_1 + 0x28);
      uVar3 = *(undefined8 *)(param_1 + 0x270);
      FUN_14010504c(local_b8,&local_90);
      FUN_14010696c(uVar9,local_b8,uVar3);
      iVar8 = ((int)uStack_98 + (int)local_a0) / 2;
      SetRect(&local_90,iVar8 + -4,uStack_98._4_4_ + -4,iVar8 + 4,uStack_98._4_4_ + 4);
      uVar9 = *(undefined8 *)(param_1 + 0x28);
      uVar3 = *(undefined8 *)(param_1 + 0x278);
      FUN_14010504c(local_b8,&local_90);
      FUN_14010678c(uVar9,local_b8,uVar3,uVar5);
      uVar9 = *(undefined8 *)(param_1 + 0x28);
      uVar3 = *(undefined8 *)(param_1 + 0x270);
      FUN_14010504c(local_b8,&local_90);
      FUN_14010696c(uVar9,local_b8,uVar3);
    }
  }
  return;
}


=== FUN_1400182a0 1400182a0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400182a0(longlong param_1,undefined8 param_2)

{
  undefined8 uVar1;
  longlong *plVar2;
  float fVar3;
  float fVar4;
  int iVar5;
  int iVar6;
  longlong lVar7;
  undefined8 uVar8;
  int iVar9;
  undefined8 uVar10;
  undefined8 *puVar11;
  int iVar12;
  longlong lVar13;
  float fVar14;
  float fVar15;
  float fVar16;
  undefined1 auStack_178 [32];
  float local_158;
  undefined1 local_148 [16];
  undefined1 local_138 [24];
  longlong *local_120;
  longlong *local_118 [2];
  int local_108;
  int local_104;
  int local_100;
  int local_fc;
  undefined1 local_f8 [16];
  int local_e8;
  int local_e4;
  int local_dc;
  int local_d8;
  int local_d4;
  int local_d0;
  int local_cc;
  undefined1 local_c8 [16];
  int local_b8;
  undefined8 local_a8;
  undefined8 uStack_a0;
  ulonglong local_98;
  
  local_98 = DAT_1403f19c0 ^ (ulonglong)auStack_178;
  FUN_14001b320(param_1,&local_108,param_2);
  uVar1 = *(undefined8 *)(param_1 + 0x28);
  if (*(int *)(param_1 + 0xb0) - 0x10U < 6) {
    uVar10 = *(undefined8 *)(param_1 + 0x288);
    FUN_14010504c(&local_a8,local_c8);
    FUN_14010696c(uVar1,&local_a8,uVar10);
    uVar1 = *(undefined8 *)(param_1 + 0x28);
    if (*(int *)(param_1 + 0xb0) == 0x14) {
      uVar10 = *(undefined8 *)(param_1 + 0x2b8);
    }
    else {
      uVar10 = *(undefined8 *)(param_1 + 0x2b0);
    }
    FUN_14010504c(&local_a8,&local_108);
    FUN_14010696c(uVar1,&local_a8,uVar10);
    local_118[0] = (longlong *)0x0;
    local_120 = (longlong *)0x0;
    lVar7 = FUN_140105a08();
    FUN_140106aec(lVar7,0,0);
    (**(code **)(**(longlong **)(lVar7 + 0x18) + 0x50))(*(longlong **)(lVar7 + 0x18),local_118);
    fVar4 = DAT_140398758;
    fVar3 = DAT_1403986f0;
    fVar15 = DAT_14039860c;
    if (local_118[0] != (longlong *)0x0) {
      (**(code **)(*local_118[0] + 0x88))(local_118[0],&local_120);
      if (local_120 != (longlong *)0x0) {
        fVar16 = (float)(local_108 + local_100) * fVar15;
        fVar14 = (float)(local_104 + local_fc) * fVar15;
        (**(code **)(*local_120 + 0x28))(local_120,CONCAT44(fVar14 - fVar3,fVar16),0);
        fVar14 = fVar14 + fVar3;
        (**(code **)(*local_120 + 0x50))(local_120,CONCAT44(fVar14,fVar16 - fVar4));
        (**(code **)(*local_120 + 0x50))(local_120,CONCAT44(fVar14,fVar16 + fVar4));
        (**(code **)(*local_120 + 0x40))(local_120,1);
        (**(code **)(*local_120 + 0x48))();
        plVar2 = *(longlong **)(*(longlong *)(param_1 + 0x28) + 8);
        if (*(int *)(param_1 + 0xb0) == 0x14) {
          lVar7 = *(longlong *)(param_1 + 0x2a8);
        }
        else {
          lVar7 = *(longlong *)(param_1 + 0x2a0);
        }
        (**(code **)(*plVar2 + 0xb8))(plVar2,local_118[0],*(undefined8 *)(lVar7 + 0x28),0);
        (**(code **)(*local_120 + 0x10))();
        local_120 = (longlong *)0x0;
      }
      (**(code **)(*local_118[0] + 0x10))();
      local_118[0] = (longlong *)0x0;
    }
    uVar1 = *(undefined8 *)(param_1 + 0x28);
    puVar11 = (undefined8 *)(param_1 + 0x2b0);
    if (*(int *)(param_1 + 0xb0) == 0x15) {
      puVar11 = (undefined8 *)(param_1 + 0x2b8);
    }
    uVar10 = *puVar11;
    FUN_14010504c(&local_a8,&local_d8);
    FUN_14010696c(uVar1,&local_a8,uVar10);
    local_118[0] = (longlong *)0x0;
    local_120 = (longlong *)0x0;
    lVar7 = FUN_140105a08();
    FUN_140106aec(lVar7,0,0);
    (**(code **)(**(longlong **)(lVar7 + 0x18) + 0x50))(*(longlong **)(lVar7 + 0x18),local_118);
    if (local_118[0] != (longlong *)0x0) {
      (**(code **)(*local_118[0] + 0x88))(local_118[0],&local_120);
      if (local_120 != (longlong *)0x0) {
        fVar14 = (float)(local_d8 + local_d0) * fVar15;
        fVar15 = (float)(local_d4 + local_cc) * fVar15;
        (**(code **)(*local_120 + 0x28))(local_120,CONCAT44(fVar15 + fVar3,fVar14),0);
        fVar15 = fVar15 - fVar3;
        (**(code **)(*local_120 + 0x50))(local_120,CONCAT44(fVar15,fVar14 - fVar4));
        (**(code **)(*local_120 + 0x50))(local_120,CONCAT44(fVar15,fVar14 + fVar4));
        (**(code **)(*local_120 + 0x40))(local_120,1);
        (**(code **)(*local_120 + 0x48))();
        plVar2 = *(longlong **)(*(longlong *)(param_1 + 0x28) + 8);
        if (*(int *)(param_1 + 0xb0) == 0x15) {
          lVar7 = *(longlong *)(param_1 + 0x2a8);
        }
        else {
          lVar7 = *(longlong *)(param_1 + 0x2a0);
        }
        (**(code **)(*plVar2 + 0xb8))(plVar2,local_118[0],*(undefined8 *)(lVar7 + 0x28),0);
        (**(code **)(*local_120 + 0x10))();
        local_120 = (longlong *)0x0;
      }
      (**(code **)(*local_118[0] + 0x10))();
      local_118[0] = (longlong *)0x0;
    }
    uVar1 = *(undefined8 *)(param_1 + 0x28);
    uVar10 = *(undefined8 *)(param_1 + 0x288);
    FUN_14010504c(&local_a8,&local_e8);
    FUN_14010696c(uVar1,&local_a8,uVar10);
    if (0x14 < local_dc - local_e4) {
      uVar1 = *(undefined8 *)(param_1 + 0x28);
      uVar10 = *(undefined8 *)(param_1 + 0x298);
      uVar8 = FUN_140105020(&local_a8);
      FUN_14010504c(local_148,local_f8);
      uVar8 = FUN_14010510c(local_138,local_148,uVar8);
      FUN_1401069c4(uVar1,uVar8,uVar10);
    }
  }
  else {
    uVar10 = *(undefined8 *)(param_1 + 0x298);
    iVar5 = (local_f8._8_4_ + local_f8._0_4_) / 2;
    local_a8 = CONCAT44(local_f8._4_4_,iVar5 + 2);
    uStack_a0 = CONCAT44(local_f8._12_4_,iVar5 + 4);
    FUN_14010504c(local_118,&local_a8);
    FUN_14010696c(uVar1,local_118,uVar10);
    local_e8 = local_e8 + 5;
  }
  iVar5 = 0xf0;
  lVar7 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x1f0);
  for (lVar13 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x1e8); lVar13 != lVar7;
      lVar13 = lVar13 + 0x18) {
    if ((*(longlong *)(param_1 + 8) == 0) || (*(longlong *)(param_1 + 0x20) == 0)) {
      iVar12 = 0x1e0;
    }
    else {
      iVar6 = *(int *)(*(longlong *)(param_1 + 8) + 0x48);
      if (iVar6 == 1) {
        iVar12 = 0xf0;
      }
      else if (iVar6 == 2) {
        iVar12 = 0xa0;
      }
      else if (iVar6 == 3) {
        iVar12 = 0x78;
      }
      else if (iVar6 == 4) {
        iVar12 = 0x60;
      }
      else if (iVar6 == 5) {
        iVar12 = 0x30;
      }
      else if (iVar6 == 6) {
        iVar12 = 0x18;
      }
      else if (iVar6 == 7) {
        iVar12 = 0xc;
      }
      else if (iVar6 == 8) {
        iVar12 = 6;
      }
      else {
        iVar12 = 0x1e0;
        if (8 < iVar6) {
          iVar12 = 3;
        }
      }
    }
    iVar9 = local_dc - local_e4;
    iVar6 = FUN_14004ab60(*(undefined8 *)(*(longlong *)(param_1 + 0x20) + 0x180),lVar13);
    uVar1 = *(undefined8 *)(param_1 + 0x28);
    uVar10 = *(undefined8 *)(param_1 + 0x118);
    local_158 = (float)((local_dc - ((iVar6 + iVar12) * iVar9) / local_b8) + 4);
    uVar8 = FUN_140105084(local_148);
    FUN_14010696c(uVar1,uVar8,uVar10);
  }
  lVar7 = *(longlong *)(param_1 + 8);
  if ((lVar7 == 0) || (*(longlong *)(param_1 + 0x20) == 0)) {
    iVar5 = 0x1e0;
  }
  else {
    iVar12 = *(int *)(lVar7 + 0x48);
    if (iVar12 != 1) {
      if (iVar12 == 2) {
        iVar5 = 0xa0;
      }
      else if (iVar12 == 3) {
        iVar5 = 0x78;
      }
      else if (iVar12 == 4) {
        iVar5 = 0x60;
      }
      else if (iVar12 == 5) {
        iVar5 = 0x30;
      }
      else if (iVar12 == 6) {
        iVar5 = 0x18;
      }
      else if (iVar12 == 7) {
        iVar5 = 0xc;
      }
      else if (iVar12 == 8) {
        iVar5 = 6;
      }
      else {
        iVar5 = 0x1e0;
        if (8 < iVar12) {
          iVar5 = 3;
        }
      }
    }
  }
  uVar1 = *(undefined8 *)(param_1 + 0x28);
  uVar10 = *(undefined8 *)(param_1 + 0xd8);
  local_158 = (float)((local_dc -
                      ((*(int *)(lVar7 + 0x28) + iVar5) * (local_dc - local_e4)) / local_b8) + 1);
  uVar8 = FUN_140105084(local_148);
  FUN_14010696c(uVar1,uVar8,uVar10);
  return;
}


