=== FUN_1400b48a0 1400b48a0

undefined ** FUN_1400b48a0(void)

{
  return &PTR_s_CPaneWaveform_140392280;
}


=== FUN_1400b48b0 1400b48b0

undefined8 FUN_1400b48b0(void)

{
  return 0x140392208;
}


=== FUN_1400b48c0 1400b48c0

CDockablePane * FUN_1400b48c0(CDockablePane *param_1,ulonglong param_2)

{
  *(undefined ***)param_1 = CPaneWaveform::vftable;
  FUN_1400b4b30(param_1 + 0x4e0);
  CDockablePane::~CDockablePane(param_1);
  if ((param_2 & 1) != 0) {
    if ((param_2 & 4) == 0) {
      FUN_1400f3180();
      return param_1;
    }
    _guard_check_icall(param_1,0x830);
  }
  return param_1;
}


=== FUN_1400b4930 1400b4930

void FUN_1400b4930(longlong *param_1,char param_2)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  undefined8 local_18;
  longlong *local_10;
  
  param_1[0xb9] = 0;
  param_1[0xba] = 0;
  plVar4 = (longlong *)param_1[0xbc];
  param_1[0xbb] = 0;
  param_1[0xbc] = 0;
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
  if (param_2 == '\0') {
    plVar4 = (longlong *)FUN_14010423c();
    if (plVar4 != (longlong *)0x0) {
      lVar5 = (**(code **)(*plVar4 + 0xe8))(plVar4);
      if (lVar5 != 0) {
        lVar5 = FUN_14014f27c(lVar5);
        if ((lVar5 != 0) && (*(longlong *)(lVar5 + 0xe8) != 0)) {
          param_1[0xb9] = *(longlong *)(lVar5 + 0xe8);
          param_1[0xba] = lVar5;
          if (*(longlong *)(lVar5 + 0x100) != 0) {
            LOCK();
            piVar2 = (int *)(*(longlong *)(lVar5 + 0x100) + 8);
            *piVar2 = *piVar2 + 1;
            UNLOCK();
          }
          local_18 = *(undefined8 *)(lVar5 + 0xf8);
          local_10 = *(longlong **)(lVar5 + 0x100);
          FUN_140004910(param_1 + 0xbb,&local_18);
          plVar4 = local_10;
          if (local_10 != (longlong *)0x0) {
            LOCK();
            plVar1 = local_10 + 1;
            lVar5 = *plVar1;
            *(int *)plVar1 = (int)*plVar1 + -1;
            UNLOCK();
            if ((int)lVar5 == 1) {
              (**(code **)*local_10)(local_10);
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
          (**(code **)(*param_1 + 0x748))(param_1);
        }
      }
    }
  }
  return;
}


=== FUN_1400b4aa0 1400b4aa0

void FUN_1400b4aa0(longlong param_1)

{
                    /* WARNING: Could not recover jumptable at 0x0001400b4aaa. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (**(code **)(*(longlong *)(param_1 + 0x4e0) + 0x2d0))();
  return;
}


=== FUN_1400b4ac0 1400b4ac0

undefined ** FUN_1400b4ac0(void)

{
  return &PTR_s_CPaneWaveformRenderTarget_140391a80;
}


=== FUN_1400b4ad0 1400b4ad0

undefined8 FUN_1400b4ad0(void)

{
  return 0x140391910;
}


=== FUN_1400b4ae0 1400b4ae0

undefined8 FUN_1400b4ae0(undefined8 param_1,ulonglong param_2)

{
  FUN_1400b4b30();
  if ((param_2 & 1) != 0) {
    if ((param_2 & 4) == 0) {
      FUN_1400f3180();
      return param_1;
    }
    _guard_check_icall(param_1,0x350);
  }
  return param_1;
}


=== FUN_1400b4b30 1400b4b30

void FUN_1400b4b30(undefined8 *param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  
  *param_1 = CPaneWaveformRenderTarget::vftable;
  FUN_140164724(param_1 + 0x34);
  plVar4 = (longlong *)param_1[0x20];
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
  FUN_1400f33c0(param_1);
  return;
}


=== FUN_1400b4bb0 1400b4bb0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1400b4bb0(longlong param_1,longlong *param_2)

{
  int *piVar1;
  longlong lVar2;
  float fVar3;
  bool bVar4;
  longlong *plVar5;
  int iVar6;
  int iVar7;
  uint uVar8;
  uint uVar9;
  undefined8 uVar10;
  undefined8 uVar11;
  undefined8 *puVar12;
  longlong *plVar13;
  longlong lVar14;
  ulonglong uVar15;
  int iVar16;
  longlong lVar17;
  undefined1 *puVar18;
  uint uVar19;
  int iVar20;
  undefined8 uVar21;
  ulonglong uVar22;
  ulonglong uVar23;
  longlong lVar24;
  int iVar25;
  longlong lVar26;
  uint uVar27;
  uint uVar28;
  int iVar29;
  double dVar30;
  undefined8 uVar31;
  undefined8 extraout_XMM0_Qb;
  float fVar32;
  float fVar33;
  double dVar34;
  double dVar35;
  undefined1 auVar36 [16];
  undefined8 *puVar37;
  undefined1 auVar38 [16];
  double dVar39;
  float fVar40;
  float fVar41;
  undefined1 auVar42 [16];
  undefined1 auVar43 [16];
  float fVar44;
  double dVar45;
  undefined1 auVar46 [16];
  undefined1 auVar47 [16];
  float fVar48;
  double dVar49;
  double dVar50;
  undefined1 auVar51 [16];
  float fVar52;
  undefined4 uVar53;
  undefined1 auStack_3e8 [32];
  ulonglong local_3c8;
  undefined8 local_3c0;
  char local_3b8;
  uint local_3b4;
  longlong local_3b0;
  uint local_3a8;
  int local_3a4;
  int local_3a0;
  int local_39c;
  ulonglong local_398;
  double local_390;
  ulonglong local_388;
  ulonglong local_380;
  undefined8 local_378;
  float local_370;
  float local_36c;
  undefined8 local_368;
  undefined8 uStack_360;
  undefined1 local_358 [16];
  undefined8 local_348;
  undefined8 uStack_340;
  undefined8 local_338;
  int local_330;
  undefined8 local_328;
  undefined8 local_320;
  longlong local_318;
  undefined8 *local_310;
  longlong local_308;
  undefined8 local_300;
  longlong *local_2f8;
  longlong *local_2f0;
  longlong *local_2e8;
  undefined1 local_2e0 [8];
  undefined8 *puStack_2d8;
  undefined8 *local_2d0;
  undefined1 local_2c0 [16];
  undefined8 *local_2b0;
  undefined1 local_2a8 [16];
  undefined8 *local_298;
  ulonglong local_290;
  undefined1 local_288 [16];
  undefined8 *local_278;
  undefined8 local_270;
  undefined1 local_268 [32];
  int local_248;
  int local_244;
  ulonglong local_e8;
  
  local_e8 = DAT_1403f19c0 ^ (ulonglong)auStack_3e8;
  uVar27 = 0;
  local_3b4 = 0;
  local_3a8 = 0;
  if (*(longlong *)(param_1 + 0xe8) == 0) {
    return;
  }
  lVar14 = *(longlong *)(param_1 + 0xf8);
  if (lVar14 == 0) {
    return;
  }
  lVar17 = *(longlong *)(param_1 + 0xf0) + 0x108;
  if (lVar17 == 0) {
    return;
  }
  local_3b0 = param_1;
  local_2f0 = param_2;
  FUN_1402d2e00(local_268,0,0x180);
  FUN_1400b65a0(local_268,lVar14);
  local_368 = 0;
  uStack_360 = 0;
  local_358 = ZEXT816(0);
  local_348 = 0;
  uStack_340 = 0;
  local_338 = 0;
  local_330 = 0;
  local_244 = *(int *)((longlong)param_2 + 0xc) - *(int *)((longlong)param_2 + 4);
  local_248 = (int)param_2[1] - (int)*param_2;
  if (local_244 < 1) goto LAB_1400b6506;
  FUN_14001b080(lVar17,local_268,&local_368);
  dVar39 = DAT_140398678;
  local_36c = 0.0;
  uVar23 = 0;
  local_380 = 0;
  iVar16 = 4;
  local_3a0 = 4;
  local_3a4 = 0;
  iVar7 = 0x780;
  plVar13 = (longlong *)0x0;
  local_2e8 = (longlong *)0x0;
  iVar29 = (int)local_338;
  iVar25 = 0;
  do {
    local_36c = (float)((uint)local_36c & 0xff);
    if (local_338._4_4_ < iVar25) {
      local_36c = 1.4013e-45;
    }
    lVar14 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x180);
    uVar22 = *(ulonglong *)(lVar14 + 0x370);
    if (uVar23 < (ulonglong)((longlong)(*(longlong *)(lVar14 + 0x378) - uVar22) >> 4)) {
      lVar14 = *(longlong *)((longlong)plVar13 + uVar22);
      if (*(int *)(lVar14 + 0x20) == local_3a4) {
        iVar16 = *(int *)(lVar14 + 0x28);
        iVar6 = *(int *)(lVar14 + 0x24) * 0x780;
        iVar7 = iVar6 / iVar16;
        uVar22 = (longlong)iVar6 % (longlong)iVar16 & 0xffffffff;
        uVar23 = uVar23 + 1;
        plVar13 = plVar13 + 2;
        local_3a0 = iVar16;
        local_380 = uVar23;
        local_2e8 = plVar13;
      }
    }
    local_39c = iVar25 + iVar7;
    if (local_39c < iVar29) {
      uVar53 = DAT_140398620;
    }
    else {
      dVar45 = (double)local_330;
      dVar34 = (double)(iVar25 - iVar29) / dVar45;
      dVar49 = (double)local_368._4_4_;
      dVar50 = (double)uStack_360._4_4_;
      dVar34 = (double)FUN_1402a8ee4(dVar49 * dVar34 + (dVar39 - dVar34) * dVar50,uVar22);
      local_370 = (float)(int)dVar34;
      uVar31 = *(undefined8 *)(param_1 + 0x158);
      uVar21 = *(undefined8 *)(local_3b0 + 0x120);
      uVar10 = FUN_140105020(&local_388);
      uVar11 = FUN_140105020(&local_308);
      uVar53 = DAT_140398620;
      local_3c0 = 0;
      local_3c8 = CONCAT44(local_3c8._4_4_,DAT_140398620);
      FUN_140106710(uVar31,uVar11,uVar10,uVar21);
      puVar12 = (undefined8 *)FUN_1400f3188(0x20);
      local_310 = puVar12;
      if (puVar12 == (undefined8 *)0x0) {
        plVar13 = (longlong *)0x0;
        lVar14 = local_3b0;
      }
      else {
        *puVar12 = 0;
        puVar12[1] = 0;
        puVar12[2] = 0;
        puVar12[3] = 0;
        uVar23 = FUN_140105020(&local_318);
        local_398 = *(ulonglong *)(local_3b0 + 0x110);
        FUN_140005450(local_2e0,local_3a4 + 1);
        local_3a8 = uVar27 | 0x21;
        local_288 = ZEXT816(0);
        local_278 = (undefined8 *)0x0;
        local_270 = 0;
        FUN_140003b50(local_288,&DAT_1403484e0,1);
        local_3a8 = uVar27 | 0x33;
        FUN_140007f40(local_2a8);
        local_3a8 = uVar27 | 0x77;
        puVar18 = local_2a8;
        if (7 < local_290) {
          puVar18 = (undefined1 *)local_2a8._0_8_;
        }
        plVar13 = (longlong *)FUN_140101490();
        if (plVar13 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
          FUN_140005e10(0x80004005);
        }
        lVar14 = (**(code **)(*plVar13 + 0x18))(plVar13);
        local_390 = (double)(lVar14 + 0x18);
        if (puVar18 == (undefined1 *)0x0) {
          lVar14 = 0;
LAB_1400b4fa0:
          FUN_140005a10(&local_390,puVar18,lVar14);
        }
        else {
          if ((undefined1 *)0xffff < puVar18) {
            lVar14 = -1;
            do {
              lVar14 = lVar14 + 1;
            } while (*(short *)(puVar18 + lVar14 * 2) != 0);
            goto LAB_1400b4fa0;
          }
          FUN_140005890(&local_390,(ulonglong)puVar18 & 0xffff);
        }
        lVar14 = local_3b0;
        uVar27 = uVar27 | 0x7f;
        local_3c0 = CONCAT44(local_3c0._4_4_,1);
        local_3c8 = uVar23;
        local_3b4 = uVar27;
        local_3a8 = uVar27;
        plVar13 = (longlong *)
                  FUN_14010530c(puVar12,*(undefined8 *)(local_3b0 + 0x158),&local_390,local_398);
      }
      if ((uVar27 & 8) != 0) {
        uVar27 = uVar27 & 0xfffffff7;
        LOCK();
        piVar1 = (int *)((longlong)local_390 + -8);
        iVar29 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        local_3b4 = uVar27;
        if (iVar29 < 2) {
          (**(code **)(**(longlong **)((longlong)local_390 + -0x18) + 8))();
        }
      }
      if ((uVar27 & 4) != 0) {
        uVar27 = uVar27 & 0xfffffffb;
        local_3b4 = uVar27;
        FUN_140002a40(local_2a8);
      }
      if ((uVar27 & 2) != 0) {
        uVar27 = uVar27 & 0xfffffffd;
        local_3b4 = uVar27;
        FUN_140002a40(local_288);
      }
      if ((uVar27 & 1) != 0) {
        uVar27 = uVar27 & 0xfffffffe;
        local_3b4 = uVar27;
        FUN_140002a40(local_2e0);
      }
      (**(code **)(*(longlong *)plVar13[3] + 0x18))((longlong *)plVar13[3],0);
      uVar31 = *(undefined8 *)(lVar14 + 0x158);
      uVar21 = *(undefined8 *)(lVar14 + 0x118);
      uVar10 = FUN_140105020(&local_378);
      local_3c8 = local_3c8 & 0xffffffff00000000;
      FUN_14010686c(uVar31,uVar10,plVar13,uVar21);
      (**(code **)(*plVar13 + 8))(plVar13,1);
      iVar29 = local_3a0;
      uVar19 = 1;
      iVar6 = (int)(0x780 / (longlong)iVar16) / 2;
      if (iVar6 < iVar7) {
        do {
          dVar34 = (double)((iVar6 + iVar25) - (int)local_338) / dVar45;
          FUN_1402a8ee4(dVar49 * dVar34 + (dVar39 - dVar34) * dVar50);
          uVar31 = *(undefined8 *)(local_3b0 + 0x158);
          if ((uVar19 & 1) == 0) {
            uVar21 = *(undefined8 *)(local_3b0 + 0x128);
          }
          else {
            uVar21 = *(undefined8 *)(local_3b0 + 0x130);
          }
          uVar10 = FUN_140105020(&local_320);
          uVar11 = FUN_140105020(&local_328);
          local_3c0 = 0;
          local_3c8 = CONCAT44(local_3c8._4_4_,uVar53);
          FUN_140106710(uVar31,uVar11,uVar10,uVar21);
          uVar19 = uVar19 + 1;
          iVar6 = ((int)(uVar19 * 0x780) / iVar29) / 2;
        } while (iVar6 < iVar7);
        iVar16 = local_3a0;
        uVar27 = local_3b4;
      }
      param_1 = local_3b0;
      plVar13 = local_2e8;
      uVar23 = local_380;
      iVar29 = (int)local_338;
    }
    plVar5 = local_2f0;
    fVar48 = DAT_14039860c;
    local_3a4 = local_3a4 + 1;
    iVar25 = local_39c;
  } while (SUB41(local_36c,0) == '\0');
  uVar31 = *(undefined8 *)(param_1 + 0x158);
  uVar21 = *(undefined8 *)(local_3b0 + 0x128);
  uVar10 = FUN_140105020(&local_398,(float)((int)local_2f0[1] - (int)*local_2f0) * DAT_14039860c);
  uVar11 = FUN_140105020(&local_388,(float)((int)plVar5[1] - (int)*plVar5) * fVar48);
  uVar27 = 0;
  local_3c0 = 0;
  local_3c8 = CONCAT44(local_3c8._4_4_,uVar53);
  FUN_140106710(uVar31,uVar11,uVar10,uVar21);
  lVar14 = *(longlong *)(local_3b0 + 0xe8);
  lVar17 = local_3b0;
  if (*(longlong *)(lVar14 + 0x1d0) != *(longlong *)(lVar14 + 0x1d8)) {
    lVar26 = *(longlong *)(lVar14 + 0x1d8) - *(longlong *)(lVar14 + 0x1d0) >> 2;
    auVar51._8_8_ = 0;
    auVar51._0_8_ = DAT_140398708;
    local_2e8 = DAT_140398708;
    auVar46 = ZEXT816(0);
    local_3b4 = 0;
    lVar17 = *(longlong *)(lVar14 + 0x180);
    dVar34 = *(double *)(lVar17 + 0x140);
    local_308 = lVar26;
    dVar45 = (double)FUN_140048b30(lVar17,local_338._4_4_);
    local_310 = (undefined8 *)(dVar45 - dVar34);
    uVar23 = local_338 & 0xffffffff;
    dVar30 = (double)FUN_140048b30(lVar17,uVar23);
    uVar19 = DAT_1403989b0;
    fVar32 = DAT_140398850;
    fVar44 = DAT_140398808;
    dVar50 = DAT_140398750;
    dVar49 = DAT_1403986f8;
    dVar45 = DAT_140398650;
    dVar35 = (double)*(float *)(lVar14 + 0x1c0);
    dVar30 = dVar35 * (dVar30 - dVar34);
    local_3a0 = (int)(dVar30 + dVar30);
    iVar16 = (int)(dVar35 * (double)local_310 + dVar35 * (double)local_310);
    dVar35 = dVar35 * (double)CONCAT44((uint)((ulonglong)dVar34 >> 0x20) ^ _UNK_140398994,
                                       SUB84(dVar34,0) ^ _DAT_140398990);
    uVar28 = (uint)(dVar35 + dVar35);
    lVar17 = local_3b0;
    local_3a8 = uVar28;
    local_3a4 = iVar16;
    if (local_3a0 < iVar16) {
      uVar22 = (ulonglong)iVar16;
      lVar24 = (longlong)local_3a0;
      _local_2e0 = ZEXT816(0);
      local_380 = uVar22;
      local_318 = lVar24;
      if (*(int *)(*(longlong *)(local_3b0 + 0xf8) + 0x48) < 8) {
        local_278 = (undefined8 *)0x0;
        local_2b0 = (undefined8 *)0x0;
        local_298 = (undefined8 *)0x0;
        local_2d0 = (undefined8 *)0x0;
        local_388 = 0;
        local_398 = 0;
        puVar12 = local_310;
        dVar39 = DAT_140398678;
        local_2c0 = _local_2e0;
        local_2a8 = _local_2e0;
        local_288 = _local_2e0;
LAB_1400b5400:
        lVar2 = *(longlong *)(lVar14 + 0x180);
        if (local_388 <
            (ulonglong)(*(longlong *)(lVar2 + 0x360) - *(longlong *)(lVar2 + 0x358) >> 4)) {
          local_39c = *(int *)(*(longlong *)(*(longlong *)(lVar2 + 0x358) + local_398) + 0x20);
          auVar46._0_8_ =
               auVar46._0_8_ +
               ((double)(int)(local_39c - uVar27) / DAT_140398750) /
               ((auVar51._0_8_ * DAT_140398650) / DAT_1403986f8);
        }
        else {
          auVar46._0_8_ = (double)puVar12 + *(double *)(lVar2 + 0x140);
          auVar46._8_8_ = 0;
          local_39c = local_338._4_4_;
        }
        local_390 = auVar46._0_8_;
        if ((int)uVar27 < local_39c) {
          dVar34 = (double)*(float *)(lVar14 + 0x1c0) * (local_390 - *(double *)(lVar2 + 0x140));
          uVar8 = (uint)(dVar34 + dVar34);
          uVar9 = (uint)lVar26;
          if ((int)uVar8 < (int)local_308) {
            uVar9 = uVar8;
          }
          local_36c = (float)local_330;
          dVar45 = (double)((float)(local_39c - (int)uVar23) / local_36c);
          dVar34 = (double)((float)(int)(uVar27 - (int)uVar23) / local_36c);
          local_370 = (float)uStack_360._4_4_;
          local_2f0 = (longlong *)CONCAT44(local_2f0._4_4_,(float)local_368._4_4_);
          iVar16 = (int)((float)(int)(uVar9 - uVar28) /
                        ((float)((dVar39 - dVar34) * (double)uStack_360._4_4_ +
                                dVar34 * (double)local_368._4_4_) -
                        (float)((dVar39 - dVar45) * (double)uStack_360._4_4_ +
                               dVar45 * (double)local_368._4_4_)));
          local_2f8 = (longlong *)CONCAT44(local_2f8._4_4_,iVar16);
          iVar29 = ((int)((iVar16 >> 0x1f & 0x3ffU) + iVar16) >> 10) + 1;
          lVar14 = (longlong)(int)local_3a8;
          local_3b8 = '\0';
          if (((local_3a0 <= (int)uVar9) && ((int)local_3a8 <= local_3a4)) &&
             ((int)local_3a8 < (int)uVar9)) {
            uVar27 = local_3a8;
            do {
              if (local_3b8 != '\0') goto LAB_1400b5a5a;
              fVar48 = 0.0;
              auVar38 = ZEXT816(0);
              auVar36 = ZEXT816(0);
              auVar42 = ZEXT816(0);
              uVar28 = uVar9;
              if ((int)(uVar27 + iVar16) < (int)uVar9) {
                uVar28 = uVar27 + iVar16;
              }
              uVar23 = 0;
              uVar15 = 0;
              fVar40 = fVar44;
              fVar52 = fVar32;
              if (lVar14 < (int)uVar28) {
                do {
                  if ((longlong)uVar22 < lVar14) {
                    local_3b8 = '\x01';
                    break;
                  }
                  if ((lVar24 <= lVar14) && (-1 < lVar14)) {
                    fVar33 = *(float *)(*(longlong *)(*(longlong *)(lVar17 + 0xe8) + 0x1d0) +
                                       lVar14 * 4);
                    if (0.0 <= fVar33) {
                      auVar36._0_4_ = auVar36._0_4_ + fVar33;
                      auVar42._0_4_ = auVar42._0_4_ + fVar33 * fVar33;
                      uVar15 = uVar15 + 1;
                    }
                    else {
                      fVar48 = fVar48 + fVar33;
                      auVar38._0_4_ = auVar38._0_4_ + fVar33 * fVar33;
                      uVar23 = uVar23 + 1;
                    }
                    if (fVar33 <= fVar40) {
                      fVar40 = fVar33;
                    }
                    if (fVar52 <= fVar33) {
                      fVar52 = fVar33;
                    }
                  }
                  uVar27 = uVar27 + iVar29;
                  lVar14 = lVar14 + iVar29;
                } while (lVar14 < (int)uVar28);
                if (uVar23 == 0) {
                  if (uVar15 == 0) goto LAB_1400b59b2;
                  fVar48 = 0.0;
                }
                else if ((longlong)uVar23 < 0) {
                  fVar48 = fVar48 / (float)uVar23 + fVar48 / (float)uVar23;
                }
                else {
                  fVar48 = fVar48 / (float)(longlong)uVar23 + fVar48 / (float)(longlong)uVar23;
                }
                if (fVar48 <= fVar40) {
                  fVar48 = fVar40;
                }
                if (uVar15 == 0) {
                  fVar33 = 0.0;
                }
                else if ((longlong)uVar15 < 0) {
                  fVar33 = auVar36._0_4_ / (float)uVar15;
                  fVar33 = fVar33 + fVar33;
                }
                else {
                  fVar33 = auVar36._0_4_ / (float)(longlong)uVar15;
                  fVar33 = fVar33 + fVar33;
                }
                fVar3 = fVar52;
                if (fVar33 <= fVar52) {
                  fVar3 = fVar33;
                }
                if (uVar23 == 0) {
                  auVar47 = ZEXT816(0);
                }
                else {
                  fVar33 = auVar38._0_4_ / (float)uVar23;
                  if (fVar33 < 0.0) {
                    uVar31 = FUN_1402d1fc8();
                    auVar47._0_4_ = (uint)uVar31 ^ uVar19;
                    auVar47._4_4_ = (undefined4)((ulonglong)uVar31 >> 0x20);
                    auVar47._8_4_ = (int)extraout_XMM0_Qb;
                    auVar47._12_4_ = (int)((ulonglong)extraout_XMM0_Qb >> 0x20);
                  }
                  else {
                    auVar47 = ZEXT416((uint)SQRT(fVar33) ^ uVar19);
                  }
                }
                if (auVar47._0_4_ <= fVar40) {
                  auVar47._0_4_ = (uint)fVar40;
                }
                if (uVar15 == 0) {
                  fVar40 = 0.0;
                }
                else {
                  fVar40 = auVar42._0_4_ / (float)uVar15;
                  if (fVar40 < 0.0) {
                    fVar40 = (float)FUN_1402d1fc8();
                  }
                  else {
                    fVar40 = SQRT(fVar40);
                  }
                }
                fVar33 = DAT_14039860c;
                if (fVar40 <= fVar52) {
                  fVar52 = fVar40;
                }
                dVar39 = (double)(((float)(int)uVar27 - (float)(int)local_3a8) /
                                 ((float)(int)uVar9 - (float)(int)local_3a8));
                dVar39 = (double)(((float)((DAT_140398678 - dVar39) * (double)(int)local_3b4 +
                                          (double)local_39c * dVar39) - (float)(int)local_338) /
                                 local_36c);
                fVar41 = (float)((DAT_140398678 - dVar39) * (double)local_370 +
                                (double)local_2f0._0_4_ * dVar39);
                fVar40 = (float)((int)plVar5[1] - (int)*plVar5) * DAT_14039860c;
                fVar40 = fVar40 * fVar48 + fVar40;
                local_300 = CONCAT44(fVar41,fVar40);
                if ((undefined8 *)local_288._8_8_ == local_278) {
                  FUN_140020ea0(local_288,local_288._8_8_,&local_300);
                }
                else {
                  local_300 = CONCAT44(fVar41,fVar40);
                  *(undefined8 *)local_288._8_8_ = local_300;
                  local_288._8_8_ = (undefined8 *)(local_288._8_8_ + 8);
                }
                fVar48 = (float)((int)plVar5[1] - (int)*plVar5) * fVar33;
                fVar48 = fVar48 * fVar3 + fVar48;
                local_328 = CONCAT44(fVar41,fVar48);
                if ((undefined8 *)local_2c0._8_8_ == local_2b0) {
                  FUN_140020ea0(local_2c0,local_2c0._8_8_,&local_328);
                }
                else {
                  local_328 = CONCAT44(fVar41,fVar48);
                  *(undefined8 *)local_2c0._8_8_ = local_328;
                  local_2c0._8_8_ = (undefined8 *)(local_2c0._8_8_ + 8);
                }
                fVar48 = (float)((int)plVar5[1] - (int)*plVar5) * fVar33;
                fVar48 = fVar48 * auVar47._0_4_ + fVar48;
                local_320 = CONCAT44(fVar41,fVar48);
                if ((undefined8 *)local_2a8._8_8_ == local_298) {
                  FUN_140020ea0(local_2a8,local_2a8._8_8_,&local_320);
                }
                else {
                  local_320 = CONCAT44(fVar41,fVar48);
                  *(undefined8 *)local_2a8._8_8_ = local_320;
                  local_2a8._8_8_ = (undefined8 *)(local_2a8._8_8_ + 8);
                }
                fVar33 = (float)((int)plVar5[1] - (int)*plVar5) * fVar33;
                fVar33 = fVar33 * fVar52 + fVar33;
                local_378 = CONCAT44(fVar41,fVar33);
                if (puStack_2d8 == local_2d0) {
                  FUN_140020ea0(local_2e0,puStack_2d8,&local_378);
                }
                else {
                  local_378 = CONCAT44(fVar41,fVar33);
                  *puStack_2d8 = local_378;
                  puStack_2d8 = puStack_2d8 + 1;
                }
                uVar22 = local_380;
                lVar24 = local_318;
                lVar17 = local_3b0;
              }
LAB_1400b59b2:
              if ((int)uVar9 <= (int)uVar27) goto code_r0x0001400b59be;
              iVar16 = (int)local_2f8;
            } while( true );
          }
          goto LAB_1400b59ec;
        }
        goto LAB_1400b5a01;
      }
      local_2d0 = (undefined8 *)0x0;
      local_398 = 0;
      local_388 = 0;
      puStack_2d8 = (undefined8 *)0x0;
      puVar12 = puStack_2d8;
      puVar37 = local_310;
      do {
        lVar24 = *(longlong *)(lVar14 + 0x180);
        if (local_398 <
            (ulonglong)(*(longlong *)(lVar24 + 0x360) - *(longlong *)(lVar24 + 0x358) >> 4)) {
          iVar29 = *(int *)(*(longlong *)(local_388 + *(longlong *)(lVar24 + 0x358)) + 0x20);
          local_390 = auVar46._0_8_ +
                      ((double)(int)(iVar29 - uVar27) / dVar50) /
                      ((auVar51._0_8_ * dVar45) / dVar49);
        }
        else {
          local_390 = (double)puVar37 + *(double *)(lVar24 + 0x140);
          iVar29 = local_338._4_4_;
        }
        if ((int)uVar27 < iVar29) {
          dVar34 = (double)*(float *)(lVar14 + 0x1c0) * (local_390 - *(double *)(lVar24 + 0x140));
          uVar9 = (uint)(dVar34 + dVar34);
          uVar19 = (uint)lVar26;
          if ((int)uVar9 < (int)(uint)lVar26) {
            uVar19 = uVar9;
          }
          fVar44 = (float)local_330;
          dVar34 = (double)((float)(int)(uVar27 - (int)local_338) / fVar44);
          dVar30 = (double)((float)(iVar29 - (int)local_338) / fVar44);
          iVar7 = uStack_360._4_4_;
          iVar25 = local_368._4_4_;
          iVar6 = (int)((float)(int)(uVar19 - uVar28) /
                       ((float)((dVar39 - dVar34) * (double)uStack_360._4_4_ +
                               dVar34 * (double)local_368._4_4_) -
                       (float)((dVar39 - dVar30) * (double)uStack_360._4_4_ +
                              dVar30 * (double)local_368._4_4_)));
          local_2f8 = (longlong *)CONCAT44(local_2f8._4_4_,iVar6);
          iVar20 = ((int)((iVar6 >> 0x1f & 0x3ffU) + iVar6) >> 10) + 1;
          bVar4 = false;
          if (((local_3a0 <= (int)uVar19) && ((int)uVar28 <= iVar16)) && ((int)uVar28 < (int)uVar19)
             ) {
            lVar14 = (longlong)(int)uVar28;
            do {
              if (bVar4) break;
              auVar43 = ZEXT816(0);
              uVar27 = uVar19;
              if ((int)(uVar28 + iVar6) < (int)uVar19) {
                uVar27 = uVar28 + iVar6;
              }
              uVar23 = 0;
              if (lVar14 < (int)uVar27) {
                do {
                  if ((longlong)local_380 < lVar14) {
                    bVar4 = true;
                    break;
                  }
                  if ((local_318 <= lVar14) && (-1 < lVar14)) {
                    auVar43._0_4_ =
                         auVar43._0_4_ +
                         *(float *)(*(longlong *)(*(longlong *)(lVar17 + 0xe8) + 0x1d0) + lVar14 * 4
                                   );
                    uVar23 = uVar23 + 1;
                  }
                  uVar28 = uVar28 + iVar20;
                  lVar14 = lVar14 + iVar20;
                } while (lVar14 < (int)uVar27);
                if (uVar23 != 0) {
                  dVar34 = (double)(((float)(int)uVar28 - (float)(int)local_3a8) /
                                   ((float)(int)uVar19 - (float)(int)local_3a8));
                  dVar34 = (double)(((float)((dVar39 - dVar34) * (double)(int)local_3b4 +
                                            (double)iVar29 * dVar34) - (float)(int)local_338) /
                                   fVar44);
                  fVar40 = (float)((dVar39 - dVar34) * (double)iVar7 + (double)iVar25 * dVar34);
                  fVar32 = (float)((int)local_2f0[1] - (int)*local_2f0) * fVar48;
                  fVar32 = (auVar43._0_4_ / (float)uVar23) * fVar32 + fVar32;
                  local_378 = CONCAT44(fVar40,fVar32);
                  if (puVar12 == local_2d0) {
                    FUN_140020ea0(local_2e0,puVar12,&local_378);
                    puVar12 = puStack_2d8;
                    lVar17 = local_3b0;
                  }
                  else {
                    local_378 = CONCAT44(fVar40,fVar32);
                    *puVar12 = local_378;
                    puVar12 = (undefined8 *)((longlong)puStack_2d8 + 8);
                    puStack_2d8 = puVar12;
                  }
                }
              }
              iVar6 = (int)local_2f8;
            } while ((int)uVar28 < (int)uVar19);
            iVar16 = local_3a4;
          }
          auVar51._8_8_ = 0;
          auVar51._0_8_ = local_2e8;
          lVar26 = local_308;
          uVar28 = uVar19;
          uVar27 = local_3b4;
          puVar37 = local_310;
          local_3a8 = uVar19;
        }
        lVar14 = *(longlong *)(lVar17 + 0xe8);
        lVar24 = *(longlong *)(*(longlong *)(lVar14 + 0x180) + 0x358);
        uVar23 = *(longlong *)(*(longlong *)(lVar14 + 0x180) + 0x360) - lVar24 >> 4;
        if (local_398 < uVar23) {
          lVar24 = *(longlong *)(lVar24 + local_388);
          uVar27 = *(uint *)(lVar24 + 0x20);
          local_2e8 = *(longlong **)(lVar24 + 0x28);
          auVar51._8_8_ = 0;
          auVar51._0_8_ = local_2e8;
          local_3b4 = uVar27;
        }
        local_398 = local_398 + 1;
        local_388 = local_388 + 0x10;
        auVar46._8_8_ = 0;
        auVar46._0_8_ = local_390;
      } while (local_398 <= uVar23);
      if ((longlong)puVar12 - (longlong)local_2e0 >> 3 != 0) {
        local_2e8 = (longlong *)0x0;
        local_2f8 = (longlong *)0x0;
        lVar14 = FUN_140105a08();
        FUN_140106aec(lVar14,0,0);
        (**(code **)(**(longlong **)(lVar14 + 0x18) + 0x50))
                  (*(longlong **)(lVar14 + 0x18),&local_2e8);
        if (local_2e8 != (longlong *)0x0) {
          (**(code **)(*local_2e8 + 0x88))(local_2e8,&local_2f8);
          if (local_2f8 != (longlong *)0x0) {
            (**(code **)(*local_2f8 + 0x28))(local_2f8,*(undefined8 *)local_2e0,1);
            (**(code **)(*local_2f8 + 0x30))
                      (local_2f8,(longlong)local_2e0 + 8,
                       (int)((longlong)puStack_2d8 - (longlong)local_2e0 >> 3) + -1);
            (**(code **)(*local_2f8 + 0x40))(local_2f8,0);
            (**(code **)(*local_2f8 + 0x48))();
            plVar13 = *(longlong **)(*(longlong *)(local_3b0 + 0x158) + 8);
            local_3c8 = 0;
            (**(code **)(*plVar13 + 0xb0))
                      (plVar13,local_2e8,*(undefined8 *)(*(longlong *)(local_3b0 + 0x140) + 0x28));
            (**(code **)(*local_2f8 + 0x10))();
            local_2f8 = (longlong *)0x0;
          }
          (**(code **)(*local_2e8 + 0x10))();
        }
        lVar17 = local_3b0;
      }
      if (local_2e0 == (undefined1  [8])0x0) {
        uVar53 = DAT_140398620;
      }
      else {
        uVar23 = ((longlong)local_2d0 - (longlong)local_2e0 >> 3) * 8;
        if (0xfff < uVar23) {
          if (0x1f < ((longlong)local_2e0 - *(longlong *)((longlong)local_2e0 + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
            FUN_1402a2d34(*(longlong *)((longlong)local_2e0 + -8),uVar23 + 0x27);
          }
        }
        FUN_140004c40();
        lVar17 = local_3b0;
        uVar53 = DAT_140398620;
      }
    }
  }
LAB_1400b6360:
  lVar14 = *(longlong *)(lVar17 + 0xf8);
  if (*(char *)(lVar14 + 0x30) == '\0') {
    iVar16 = *(int *)(lVar14 + 0x28);
    if (((int)local_338 <= iVar16) && (iVar16 <= local_338._4_4_)) {
      dVar34 = (double)(iVar16 - (int)local_338) / (double)local_330;
      dVar39 = (double)local_368._4_4_ * dVar34;
      goto LAB_1400b6415;
    }
  }
  else {
    iVar16 = *(int *)(lVar14 + 0x2c);
    if (((int)local_338 <= iVar16) && (iVar16 <= local_338._4_4_)) {
      dVar39 = (double)(uStack_360 >> 0x20);
      dVar34 = (double)local_368._4_4_ * ((double)(iVar16 - (int)local_338) / (double)local_330);
LAB_1400b6415:
      FUN_1402a8ee4(local_338 & 0xffffffff,dVar39,dVar34);
      uVar31 = *(undefined8 *)(local_3b0 + 0x158);
      uVar21 = *(undefined8 *)(local_3b0 + 0x138);
      uVar10 = FUN_140105020(&local_398);
      uVar11 = FUN_140105020(&local_388);
      local_3c0 = 0;
      local_3c8 = CONCAT44(local_3c8._4_4_,uVar53);
      FUN_140106710(uVar31,uVar11,uVar10,uVar21);
      lVar17 = local_3b0;
    }
  }
  if (*(char *)(lVar17 + 0x164) != '\0') {
    uVar31 = *(undefined8 *)(lVar17 + 0x158);
    uVar21 = *(undefined8 *)(lVar17 + 0x150);
    uVar10 = FUN_140105020(&local_398);
    uVar11 = FUN_140105020(&local_388);
    local_3c0 = 0;
    local_3c8 = CONCAT44(local_3c8._4_4_,uVar53);
    FUN_140106710(uVar31,uVar11,uVar10,uVar21);
  }
LAB_1400b6506:
  FUN_1400b0fb0(local_268);
  return;
code_r0x0001400b59be:
  if (local_3b8 != '\0') goto LAB_1400b5a5a;
  auVar46._8_8_ = 0;
  auVar46._0_8_ = local_390;
  auVar51._8_8_ = 0;
  auVar51._0_8_ = local_2e8;
  uVar23 = local_338 & 0xffffffff;
  dVar39 = DAT_140398678;
LAB_1400b59ec:
  lVar26 = local_308;
  uVar28 = uVar9;
  uVar27 = local_3b4;
  puVar12 = local_310;
  local_3a8 = uVar9;
LAB_1400b5a01:
  lVar14 = *(longlong *)(lVar17 + 0xe8);
  lVar2 = *(longlong *)(*(longlong *)(lVar14 + 0x180) + 0x358);
  uVar15 = *(longlong *)(*(longlong *)(lVar14 + 0x180) + 0x360) - lVar2 >> 4;
  if (local_388 < uVar15) {
    lVar2 = *(longlong *)(local_398 + lVar2);
    uVar27 = *(uint *)(lVar2 + 0x20);
    local_2e8 = *(longlong **)(lVar2 + 0x28);
    auVar51._8_8_ = 0;
    auVar51._0_8_ = local_2e8;
    local_3b4 = uVar27;
  }
  local_388 = local_388 + 1;
  local_398 = local_398 + 0x10;
  if (uVar15 < local_388) goto LAB_1400b5a5a;
  goto LAB_1400b5400;
LAB_1400b5a5a:
  if ((longlong)(local_2c0._8_8_ - local_2c0._0_8_) >> 3 != 0) {
    FUN_1400202e0(local_2c0,local_2c0._8_8_,local_288._8_8_,
                  (longlong)(local_288._8_8_ - local_288._0_8_) >> 3);
    FUN_1400202e0(local_2e0,puStack_2d8,local_2a8._8_8_,
                  (longlong)(local_2a8._8_8_ - local_2a8._0_8_) >> 3);
    local_2f0 = (longlong *)0x0;
    local_2f8 = (longlong *)0x0;
    lVar14 = FUN_140105a08();
    FUN_140106aec(lVar14,0,0);
    (**(code **)(**(longlong **)(lVar14 + 0x18) + 0x50))(*(longlong **)(lVar14 + 0x18),&local_2f0);
    if (local_2f0 != (longlong *)0x0) {
      (**(code **)(*local_2f0 + 0x88))(local_2f0,&local_2f8);
      if (local_2f8 != (longlong *)0x0) {
        (**(code **)(*local_2f8 + 0x28))(local_2f8,*(undefined8 *)local_2c0._0_8_,0);
        (**(code **)(*local_2f8 + 0x30))
                  (local_2f8,local_2c0._0_8_ + 8,
                   (int)((longlong)(local_2c0._8_8_ - local_2c0._0_8_) >> 3) + -1);
        (**(code **)(*local_2f8 + 0x40))(local_2f8,1);
        (**(code **)(*local_2f8 + 0x48))();
        plVar13 = *(longlong **)(*(longlong *)(local_3b0 + 0x158) + 8);
        (**(code **)(*plVar13 + 0xb8))
                  (plVar13,local_2f0,*(undefined8 *)(*(longlong *)(local_3b0 + 0x140) + 0x28),0);
        (**(code **)(*local_2f8 + 0x10))();
        local_2f8 = (longlong *)0x0;
      }
      (**(code **)(*local_2f0 + 0x10))();
      local_2f0 = (longlong *)0x0;
    }
    lVar14 = FUN_140105a08();
    FUN_140106aec(lVar14,0,0);
    (**(code **)(**(longlong **)(lVar14 + 0x18) + 0x50))(*(longlong **)(lVar14 + 0x18),&local_2f0);
    if (local_2f0 != (longlong *)0x0) {
      (**(code **)(*local_2f0 + 0x88))(local_2f0,&local_2f8);
      if (local_2f8 != (longlong *)0x0) {
        (**(code **)(*local_2f8 + 0x28))(local_2f8,*(undefined8 *)local_2e0,0);
        (**(code **)(*local_2f8 + 0x30))
                  (local_2f8,(longlong)local_2e0 + 8,
                   (int)((longlong)puStack_2d8 - (longlong)local_2e0 >> 3) + -1);
        (**(code **)(*local_2f8 + 0x40))(local_2f8,1);
        (**(code **)(*local_2f8 + 0x48))();
        plVar13 = *(longlong **)(*(longlong *)(local_3b0 + 0x158) + 8);
        (**(code **)(*plVar13 + 0xb8))
                  (plVar13,local_2f0,*(undefined8 *)(*(longlong *)(local_3b0 + 0x148) + 0x28),0);
        (**(code **)(*local_2f8 + 0x10))();
        local_2f8 = (longlong *)0x0;
      }
      (**(code **)(*local_2f0 + 0x10))();
    }
  }
  if (local_2e0 != (undefined1  [8])0x0) {
    uVar23 = ((longlong)local_2d0 - (longlong)local_2e0 >> 3) * 8;
    if (0xfff < uVar23) {
      if (0x1f < ((longlong)local_2e0 - *(longlong *)((longlong)local_2e0 + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(*(longlong *)((longlong)local_2e0 + -8),uVar23 + 0x27);
      }
    }
    FUN_140004c40();
    _local_2e0 = ZEXT816(0);
    local_2d0 = (undefined8 *)0x0;
  }
  if (local_2a8._0_8_ != 0) {
    uVar23 = ((longlong)local_298 - local_2a8._0_8_ >> 3) * 8;
    if (0xfff < uVar23) {
      if (0x1f < (local_2a8._0_8_ - *(longlong *)(local_2a8._0_8_ + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(*(longlong *)(local_2a8._0_8_ + -8),uVar23 + 0x27);
      }
    }
    FUN_140004c40();
    local_2a8 = ZEXT816(0);
    local_298 = (undefined8 *)0x0;
  }
  if (local_2c0._0_8_ != 0) {
    uVar23 = ((longlong)local_2b0 - local_2c0._0_8_ >> 3) * 8;
    if (0xfff < uVar23) {
      if (0x1f < (local_2c0._0_8_ - *(longlong *)(local_2c0._0_8_ + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(*(longlong *)(local_2c0._0_8_ + -8),uVar23 + 0x27);
      }
    }
    FUN_140004c40();
    local_2c0 = ZEXT816(0);
    local_2b0 = (undefined8 *)0x0;
  }
  if (local_288._0_8_ != 0) {
    uVar23 = ((longlong)local_278 - local_288._0_8_ >> 3) * 8;
    if (0xfff < uVar23) {
      if (0x1f < (local_288._0_8_ - *(longlong *)(local_288._0_8_ + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(*(longlong *)(local_288._0_8_ + -8),uVar23 + 0x27);
      }
    }
    FUN_140004c40();
  }
  lVar17 = local_3b0;
  uVar53 = DAT_140398620;
  goto LAB_1400b6360;
}


