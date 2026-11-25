=== FUN_1400aa860 1400aa860

int FUN_1400aa860(longlong param_1,int param_2)

{
  int *piVar1;
  longlong *plVar2;
  float fVar3;
  int iVar4;
  int iVar5;
  int iVar6;
  int iVar7;
  longlong lVar8;
  longlong *plVar9;
  longlong lVar10;
  longlong *plVar11;
  longlong lVar12;
  longlong *plVar13;
  longlong lVar14;
  longlong *plVar15;
  
  lVar8 = *(longlong *)(param_1 + 0x68);
  if (*(longlong *)(lVar8 + 0x100) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(lVar8 + 0x100) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  plVar9 = *(longlong **)(lVar8 + 0x100);
  lVar10 = *(longlong *)(lVar8 + 0xf8);
  if (plVar9 != (longlong *)0x0) {
    LOCK();
    *(int *)(plVar9 + 1) = (int)plVar9[1] + 1;
    UNLOCK();
  }
  plVar11 = *(longlong **)(lVar8 + 0x100);
  lVar12 = *(longlong *)(lVar8 + 0xf8);
  if (plVar11 != (longlong *)0x0) {
    LOCK();
    *(int *)(plVar11 + 1) = (int)plVar11[1] + 1;
    UNLOCK();
  }
  plVar13 = *(longlong **)(lVar8 + 0x100);
  lVar14 = *(longlong *)(lVar8 + 0xf8);
  if (plVar13 != (longlong *)0x0) {
    LOCK();
    *(int *)(plVar13 + 1) = (int)plVar13[1] + 1;
    UNLOCK();
  }
  iVar5 = *(int *)(lVar10 + 0x10c);
  plVar15 = *(longlong **)(lVar8 + 0x100);
  fVar3 = *(float *)(lVar12 + 0x118);
  iVar6 = *(int *)(*(longlong *)(lVar8 + 0xf8) + 0x10c);
  iVar7 = *(int *)(lVar14 + 0x114);
  if (plVar15 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar15 + 1;
    lVar8 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar8 == 1) {
      (**(code **)*plVar15)(plVar15);
      LOCK();
      piVar1 = (int *)((longlong)plVar15 + 0xc);
      iVar4 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar4 == 1) {
        (**(code **)(*plVar15 + 8))(plVar15);
      }
    }
  }
  if (plVar13 != (longlong *)0x0) {
    LOCK();
    plVar15 = plVar13 + 1;
    lVar8 = *plVar15;
    *(int *)plVar15 = (int)*plVar15 + -1;
    UNLOCK();
    if ((int)lVar8 == 1) {
      (**(code **)*plVar13)(plVar13);
      LOCK();
      piVar1 = (int *)((longlong)plVar13 + 0xc);
      iVar4 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar4 == 1) {
        (**(code **)(*plVar13 + 8))(plVar13);
      }
    }
  }
  if (plVar11 != (longlong *)0x0) {
    LOCK();
    plVar13 = plVar11 + 1;
    lVar8 = *plVar13;
    *(int *)plVar13 = (int)*plVar13 + -1;
    UNLOCK();
    if ((int)lVar8 == 1) {
      (**(code **)*plVar11)(plVar11);
      LOCK();
      piVar1 = (int *)((longlong)plVar11 + 0xc);
      iVar4 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar4 == 1) {
        (**(code **)(*plVar11 + 8))(plVar11);
      }
    }
  }
  if (plVar9 != (longlong *)0x0) {
    LOCK();
    plVar11 = plVar9 + 1;
    lVar8 = *plVar11;
    *(int *)plVar11 = (int)*plVar11 + -1;
    UNLOCK();
    if ((int)lVar8 == 1) {
      (**(code **)*plVar9)(plVar9);
      LOCK();
      piVar1 = (int *)((longlong)plVar9 + 0xc);
      iVar4 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar4 == 1) {
        (**(code **)(*plVar9 + 8))(plVar9);
      }
    }
  }
  return (int)((float)(param_2 - iVar5) * fVar3) + iVar6 + iVar7;
}


=== FUN_140047d60 140047d60

longlong * FUN_140047d60(longlong param_1,longlong *param_2)

{
  int *piVar1;
  int iVar2;
  longlong lVar3;
  int iVar4;
  longlong lVar5;
  longlong *plVar6;
  longlong *plVar7;
  longlong lVar8;
  undefined8 uVar9;
  longlong lVar10;
  bool bVar11;
  
  *param_2 = 0;
  param_2[1] = 0;
  uVar9 = 0;
  plVar7 = (longlong *)0x0;
  lVar5 = *(longlong *)(param_1 + 0x18);
  if (lVar5 != 0) {
    iVar4 = *(int *)(lVar5 + 8);
    do {
      if (iVar4 == 0) goto LAB_140047da8;
      LOCK();
      iVar2 = *(int *)(lVar5 + 8);
      bVar11 = iVar4 == iVar2;
      if (bVar11) {
        *(int *)(lVar5 + 8) = iVar4 + 1;
      }
      else {
        iVar4 = iVar2;
      }
      UNLOCK();
    } while (!bVar11);
    uVar9 = *(undefined8 *)(param_1 + 0x10);
    plVar7 = *(longlong **)(param_1 + 0x18);
  }
LAB_140047da8:
  lVar5 = FUN_1402cebe8(uVar9,0,&ChuniChartObject::RTTI_Type_Descriptor,
                        &ChuniNote::RTTI_Type_Descriptor,0);
  if (lVar5 == 0) {
    plVar6 = (longlong *)0x0;
    lVar5 = 0;
  }
  else {
    plVar6 = plVar7;
    plVar7 = (longlong *)0x0;
  }
  *param_2 = lVar5;
  param_2[1] = (longlong)plVar6;
  do {
    while( true ) {
      if (plVar7 != (longlong *)0x0) {
        LOCK();
        plVar6 = plVar7 + 1;
        lVar5 = *plVar6;
        *(int *)plVar6 = (int)*plVar6 + -1;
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
      lVar5 = *param_2;
      lVar3 = *(longlong *)(lVar5 + 0x78);
      if ((lVar3 == 0) || (*(int *)(lVar3 + 8) == 0)) {
        return param_2;
      }
      lVar8 = 0;
      lVar10 = 0;
      iVar4 = *(int *)(lVar3 + 8);
      if (iVar4 != 0) break;
LAB_140047e55:
      *param_2 = lVar8;
      plVar7 = (longlong *)param_2[1];
      param_2[1] = lVar10;
    }
    do {
      LOCK();
      iVar2 = *(int *)(lVar3 + 8);
      bVar11 = iVar4 == iVar2;
      if (bVar11) {
        *(int *)(lVar3 + 8) = iVar4 + 1;
      }
      else {
        iVar4 = iVar2;
      }
      UNLOCK();
      if (bVar11) {
        lVar8 = *(longlong *)(lVar5 + 0x70);
        lVar10 = *(longlong *)(lVar5 + 0x78);
        goto LAB_140047e55;
      }
    } while (iVar4 != 0);
    *param_2 = 0;
    plVar7 = (longlong *)param_2[1];
    param_2[1] = 0;
  } while( true );
}


=== FUN_1400ad3a0 1400ad3a0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400ad3a0(undefined8 param_1,longlong *param_2,longlong *param_3)

{
  int *piVar1;
  int iVar2;
  char cVar3;
  longlong *plVar4;
  longlong *plVar5;
  longlong lVar6;
  longlong *plVar7;
  longlong *plVar8;
  undefined1 auStack_68 [32];
  undefined8 local_48;
  undefined4 local_40;
  longlong local_38;
  longlong *plStack_30;
  ulonglong local_28;
  
  if (param_2 != param_3) {
    local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
    do {
      if (param_2[5] != 0) {
        LOCK();
        piVar1 = (int *)(param_2[5] + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      local_38 = param_2[4];
      plVar4 = (longlong *)param_2[5];
      local_40 = *(undefined4 *)(local_38 + 0x4c);
      plVar5 = *(longlong **)(local_38 + 0x60);
      plStack_30 = plVar4;
      local_48 = param_1;
      for (plVar8 = *(longlong **)(local_38 + 0x58); plVar8 != plVar5; plVar8 = plVar8 + 2) {
        FUN_1400ad7d0(plVar8,&local_48);
        plVar7 = (longlong *)(*plVar8 + 0x58);
        if (*plVar7 != *(longlong *)(*plVar8 + 0x60)) {
          FUN_14004af90(plVar7,FUN_1400ad7d0,&local_48);
        }
      }
      if (plVar4 != (longlong *)0x0) {
        LOCK();
        plVar5 = plVar4 + 1;
        lVar6 = *plVar5;
        *(int *)plVar5 = (int)*plVar5 + -1;
        UNLOCK();
        if ((int)lVar6 == 1) {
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
      plVar4 = (longlong *)param_2[2];
      if (*(char *)((longlong)plVar4 + 0x19) == '\0') {
        cVar3 = *(char *)(*plVar4 + 0x19);
        param_2 = plVar4;
        plVar4 = (longlong *)*plVar4;
        while (cVar3 == '\0') {
          cVar3 = *(char *)(*plVar4 + 0x19);
          param_2 = plVar4;
          plVar4 = (longlong *)*plVar4;
        }
      }
      else {
        cVar3 = *(char *)(param_2[1] + 0x19);
        plVar5 = (longlong *)param_2[1];
        plVar4 = param_2;
        while ((param_2 = plVar5, cVar3 == '\0' && (plVar4 == (longlong *)param_2[2]))) {
          cVar3 = *(char *)(param_2[1] + 0x19);
          plVar5 = (longlong *)param_2[1];
          plVar4 = param_2;
        }
      }
    } while (param_2 != param_3);
  }
  return;
}


=== FUN_1400acf90 1400acf90

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 * FUN_1400acf90(longlong *param_1,undefined8 *param_2,uint param_3)

{
  int *piVar1;
  char cVar2;
  undefined8 *puVar3;
  undefined8 *puVar4;
  undefined8 *puVar5;
  undefined8 *puVar6;
  uint local_res18 [4];
  undefined1 auStack_68 [40];
  undefined1 local_40 [16];
  undefined8 local_30;
  undefined8 uStack_28;
  ulonglong local_20;
  
  local_20 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  puVar3 = (undefined8 *)*param_1;
  cVar2 = *(char *)((longlong)puVar3[1] + 0x19);
  puVar4 = puVar3;
  puVar6 = (undefined8 *)puVar3[1];
  while (cVar2 == '\0') {
    if (*(uint *)(puVar6 + 4) < param_3) {
      puVar5 = (undefined8 *)puVar6[2];
      puVar6 = puVar4;
    }
    else {
      puVar5 = (undefined8 *)*puVar6;
    }
    puVar4 = puVar6;
    puVar6 = puVar5;
    cVar2 = *(char *)((longlong)puVar5 + 0x19);
  }
  if (((*(char *)((longlong)puVar4 + 0x19) == '\0') && (*(uint *)(puVar4 + 4) <= param_3)) &&
     (puVar4 != puVar3)) {
    *param_2 = 0;
    param_2[1] = 0;
    if (puVar4[6] != 0) {
      LOCK();
      piVar1 = (int *)(puVar4[6] + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    *param_2 = puVar4[5];
    param_2[1] = puVar4[6];
  }
  else {
    local_30 = 0;
    uStack_28 = 0;
    local_res18[0] = param_3;
    FUN_1400ad9c0(&local_30);
    FUN_1400ae470(param_1,local_40,local_res18,&local_30);
    *param_2 = local_30;
    param_2[1] = uStack_28;
  }
  return param_2;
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


