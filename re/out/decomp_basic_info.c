=== FUN_140024370 140024370

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Removing unreachable block (ram,0x0001400250be) */
/* WARNING: Removing unreachable block (ram,0x000140028a16) */
/* WARNING: Removing unreachable block (ram,0x0001400288de) */
/* WARNING: Removing unreachable block (ram,0x000140028244) */
/* WARNING: Removing unreachable block (ram,0x000140028262) */
/* WARNING: Type propagation algorithm not settling */

undefined8 FUN_140024370(longlong param_1)

{
  int *piVar1;
  undefined *puVar2;
  undefined8 ******ppppppuVar3;
  bool bVar4;
  bool bVar5;
  bool bVar6;
  undefined8 *puVar7;
  undefined8 *puVar8;
  short *psVar9;
  int iVar10;
  int iVar11;
  HWND pHVar12;
  CWnd *pCVar13;
  undefined8 *puVar14;
  longlong *plVar15;
  short *psVar16;
  short *psVar17;
  ulonglong uVar18;
  undefined8 ******ppppppuVar19;
  longlong lVar20;
  undefined8 *******pppppppuVar21;
  wchar_t *pwVar22;
  longlong *plVar23;
  longlong lVar24;
  undefined8 *******pppppppuVar25;
  undefined8 *puVar26;
  ulonglong *puVar27;
  short *psVar28;
  undefined **ppuVar29;
  uint uVar30;
  uint uVar31;
  longlong lVar32;
  bool bVar33;
  bool bVar34;
  undefined8 extraout_XMM0_Qa;
  undefined8 uVar35;
  undefined8 uVar36;
  undefined8 extraout_XMM0_Qa_00;
  undefined1 auStackY_458 [32];
  longlong local_410;
  uint local_408;
  undefined4 uStack_404;
  undefined8 *******local_400;
  longlong lStack_3f8;
  undefined8 local_3f0;
  ulonglong local_3e8;
  undefined8 local_3e0;
  undefined8 *******local_3d8;
  longlong local_3d0;
  CWnd *local_3c8;
  undefined8 *******local_3b8;
  longlong local_3b0;
  longlong local_398;
  ulonglong local_390;
  undefined8 *******local_388;
  undefined8 uStack_380;
  longlong local_378;
  ulonglong local_370;
  undefined8 *******local_368;
  undefined8 uStack_360;
  longlong local_358;
  ulonglong uStack_350;
  longlong local_348 [2];
  undefined8 *******local_338;
  longlong local_330;
  undefined8 local_328;
  longlong local_320;
  undefined8 *******local_318;
  undefined8 uStack_310;
  undefined8 local_308;
  ulonglong local_300;
  undefined8 *******local_2f8;
  undefined8 uStack_2f0;
  undefined8 local_2e8;
  ulonglong local_2e0;
  uint local_2d8;
  undefined8 *******local_2c8;
  longlong local_2c0;
  undefined8 *******local_2b8;
  undefined8 local_2b0;
  undefined8 *******local_2a8;
  undefined8 local_2a0;
  undefined8 *******local_298;
  undefined8 local_290;
  undefined8 *******local_288;
  undefined8 uStack_280;
  undefined8 local_278;
  ulonglong local_270;
  undefined8 *******local_268;
  undefined8 uStack_260;
  undefined8 local_258;
  ulonglong local_250;
  undefined8 *******local_248;
  undefined8 local_240;
  undefined8 *******local_238;
  undefined8 local_230;
  undefined8 *******local_228;
  undefined8 local_220;
  undefined8 *******local_218;
  undefined8 local_210;
  undefined8 *******local_208;
  undefined8 ******ppppppuStack_200;
  undefined8 ******local_1f8;
  undefined8 ******ppppppuStack_1f0;
  undefined8 local_1e8;
  undefined8 uStack_1e0;
  undefined8 local_1d8;
  undefined8 local_1d0;
  undefined8 *local_1c8;
  undefined8 *puStack_1c0;
  undefined8 *local_1b8;
  undefined8 *local_1b0;
  undefined8 *puStack_1a8;
  undefined8 *local_1a0;
  undefined8 *******local_198;
  undefined8 uStack_190;
  longlong local_188;
  ulonglong local_180;
  tagRECT local_178;
  undefined8 local_168;
  undefined8 uStack_160;
  undefined8 local_158;
  undefined8 uStack_150;
  undefined8 local_148;
  undefined8 uStack_140;
  undefined8 local_138;
  undefined *local_128 [25];
  undefined *local_60;
  ulonglong local_58;
  
  plVar23 = &local_358;
  local_58 = DAT_1403f19c0 ^ (ulonglong)auStackY_458;
  uVar31 = 0;
  local_390 = local_390 & 0xffffffff00000000;
  local_408 = 0;
  local_2d8 = 0;
  local_3e0 = local_3e0 & 0xffffffff00000000;
  local_398 = param_1;
  FUN_140092700();
  pHVar12 = GetParent(*(HWND *)(param_1 + 0x40));
  pCVar13 = CWnd::FromHandle(pHVar12);
  local_1c8 = (undefined8 *)0x0;
  puStack_1c0 = (undefined8 *)0x0;
  local_1b8 = (undefined8 *)0x0;
  local_1b0 = (undefined8 *)0x0;
  puStack_1a8 = (undefined8 *)0x0;
  local_1a0 = (undefined8 *)0x0;
  local_168 = 0;
  uStack_160 = 0;
  local_158 = 0;
  uStack_150 = 0;
  local_148 = 0;
  uStack_140 = 0;
  local_138 = 0;
  local_3c8 = pCVar13;
  FUN_140125ab4(&local_168);
  local_388 = (undefined8 *******)0x0;
  uStack_380 = 0;
  local_378 = 0;
  local_370 = 0;
  FUN_140003b50(&local_388,&DAT_140349e80,1);
  puVar14 = (undefined8 *)FUN_14000ce10(&local_368,pCVar13 + 0x7e68,&local_388);
  if (7 < (ulonglong)puVar14[3]) {
    puVar14 = (undefined8 *)*puVar14;
  }
  iVar10 = FUN_140125dac(&local_168,puVar14,0);
  FUN_140002a40(&local_368);
  FUN_140002a40(&local_388);
  uVar30 = 0;
  if (iVar10 != 0) {
    do {
      iVar10 = FUN_14012609c(&local_168);
      plVar15 = (longlong *)FUN_14012619c(&local_168,local_348);
      lVar32 = -1;
      do {
        lVar32 = lVar32 + 1;
      } while (*(short *)(*plVar15 + lVar32 * 2) != 0);
      local_198 = (undefined8 *******)0x0;
      uStack_190 = 0;
      local_188 = 0;
      local_180 = 0;
      FUN_140003b50(&local_198);
      LOCK();
      piVar1 = (int *)(local_348[0] + -8);
      iVar11 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar11 < 2) {
        (**(code **)(**(longlong **)(local_348[0] + -0x18) + 8))();
      }
      pppppppuVar21 = &local_198;
      if (7 < local_180) {
        pppppppuVar21 = local_198;
      }
      psVar28 = (short *)((longlong)pppppppuVar21 + local_188 * 2);
      psVar17 = psVar28;
      psVar16 = (short *)FUN_14000cac0();
      if (psVar16 != psVar17) {
        do {
          psVar9 = psVar28;
          if ((*psVar16 != 0x5c) && (*psVar16 != 0x2f)) break;
          psVar16 = psVar16 + 1;
        } while (psVar16 != psVar17);
        do {
          psVar28 = psVar9;
          if (psVar16 == psVar17) break;
          psVar17 = psVar28 + -1;
          if ((*psVar17 == 0x5c) || (psVar9 = psVar17, *psVar17 == 0x2f)) break;
        } while( true );
      }
      psVar17 = (short *)thunk_FUN_1400f0db0(psVar28);
      if ((psVar28 == psVar17) || (psVar16 = psVar17 + -1, psVar28 == psVar16)) {
LAB_140024617:
        psVar16 = psVar17;
      }
      else {
        if (*psVar16 != 0x2e) {
          for (psVar16 = psVar17 + -2; psVar28 != psVar16; psVar16 = psVar16 + -1) {
            if (*psVar16 == 0x2e) goto LAB_14002461a;
          }
          goto LAB_140024617;
        }
        if ((psVar28 == psVar17 + -2) && (psVar17[-2] == 0x2e)) goto LAB_140024617;
      }
LAB_14002461a:
      local_1e8 = 0;
      uStack_1e0 = 0;
      local_1d8 = 0;
      local_1d0 = 0;
      FUN_140003b50(&local_1e8,psVar16,(longlong)psVar17 - (longlong)psVar16 >> 1);
      local_388 = (undefined8 *******)0x0;
      uStack_380 = 0;
      local_378 = 0;
      local_370 = 0;
      FUN_140003b50(&local_388,L".png",4);
      uVar30 = uVar31 | 1;
      local_3b8 = &local_388;
      if (7 < local_370) {
        local_3b8 = local_388;
      }
      local_3b0 = local_378;
      iVar11 = FUN_14000c660(&local_1e8,&local_3b8);
      if (iVar11 == 0) {
LAB_140024947:
        bVar4 = true;
      }
      else {
        local_368 = (undefined8 *******)0x0;
        uStack_360 = 0;
        local_358 = 0;
        uStack_350 = 0;
        FUN_140003b50(&local_368,L".bmp",4);
        uVar30 = uVar31 | 3;
        local_3d8 = &local_368;
        if (7 < uStack_350) {
          local_3d8 = local_368;
        }
        local_3d0 = local_358;
        iVar11 = FUN_14000c660(&local_1e8,&local_3d8);
        if (iVar11 == 0) goto LAB_140024947;
        local_2f8 = (undefined8 *******)0x0;
        uStack_2f0 = 0;
        local_2e8 = 0;
        local_2e0 = 0;
        FUN_140003b50(&local_2f8,L".jpg",4);
        uVar30 = uVar31 | 7;
        local_238 = &local_2f8;
        if (7 < local_2e0) {
          local_238 = local_2f8;
        }
        local_230 = local_2e8;
        iVar11 = FUN_14000c660(&local_1e8,&local_238);
        if (iVar11 == 0) goto LAB_140024947;
        local_318 = (undefined8 *******)0x0;
        uStack_310 = 0;
        local_308 = 0;
        local_300 = 0;
        FUN_140003b50(&local_318,L".jpeg",5);
        uVar30 = uVar31 | 0xf;
        local_248 = &local_318;
        if (7 < local_300) {
          local_248 = local_318;
        }
        local_240 = local_308;
        iVar11 = FUN_14000c660(&local_1e8,&local_248);
        if (iVar11 == 0) goto LAB_140024947;
        local_268 = (undefined8 *******)0x0;
        uStack_260 = 0;
        local_258 = 0;
        local_250 = 0;
        FUN_140003b50(&local_268,L".gif",4);
        uVar30 = uVar31 | 0x1f;
        local_298 = &local_268;
        if (7 < local_250) {
          local_298 = local_268;
        }
        local_290 = local_258;
        iVar11 = FUN_14000c660(&local_1e8,&local_298);
        if (iVar11 == 0) goto LAB_140024947;
        local_288 = (undefined8 *******)0x0;
        uStack_280 = 0;
        local_278 = 0;
        local_270 = 0;
        FUN_140003b50(&local_288,L".mp4",4);
        uVar30 = uVar31 | 0x3f;
        local_2a8 = &local_288;
        if (7 < local_270) {
          local_2a8 = local_288;
        }
        local_2a0 = local_278;
        iVar11 = FUN_14000c660(&local_1e8,&local_2a8);
        if (iVar11 == 0) goto LAB_140024947;
        local_400 = (undefined8 *******)0x0;
        lStack_3f8 = 0;
        local_3f0 = 0;
        local_3e8 = 0;
        FUN_140003b50(&local_400,L".avi",4);
        uVar30 = uVar31 | 0x7f;
        local_218 = &local_400;
        if (7 < local_3e8) {
          local_218 = local_400;
        }
        local_210 = local_3f0;
        iVar11 = FUN_14000c660(&local_1e8,&local_218);
        if (iVar11 == 0) goto LAB_140024947;
        bVar4 = false;
      }
      if ((uVar30 & 0x40) != 0) {
        uVar30 = uVar30 & 0xffffffbf;
        FUN_140002a40(&local_400);
      }
      if ((uVar30 & 0x20) != 0) {
        uVar30 = uVar30 & 0xffffffdf;
        FUN_140002a40(&local_288);
      }
      if ((uVar30 & 0x10) != 0) {
        uVar30 = uVar30 & 0xffffffef;
        FUN_140002a40(&local_268);
      }
      if ((uVar30 & 8) != 0) {
        uVar30 = uVar30 & 0xfffffff7;
        FUN_140002a40(&local_318);
      }
      if ((uVar30 & 4) != 0) {
        uVar30 = uVar30 & 0xfffffffb;
        FUN_140002a40(&local_2f8);
      }
      if ((uVar30 & 2) != 0) {
        uVar30 = uVar30 & 0xfffffffd;
        FUN_140002a40(&local_368);
      }
      if ((uVar30 & 1) != 0) {
        uVar30 = uVar30 & 0xfffffffe;
        FUN_140002a40(&local_388);
      }
      if (bVar4) {
        if (puStack_1c0 == local_1b8) {
          FUN_14002b550(&local_1c8,puStack_1c0,&local_198);
        }
        else {
          FUN_1400034a0(puStack_1c0,&local_198);
          puStack_1c0 = puStack_1c0 + 4;
        }
      }
      local_318 = (undefined8 *******)0x0;
      uStack_310 = 0;
      local_308 = 0;
      local_300 = 0;
      FUN_140003b50(&local_318,L".wav",4);
      uVar31 = uVar30 | 0x80;
      local_228 = &local_318;
      if (7 < local_300) {
        local_228 = local_318;
      }
      local_220 = local_308;
      iVar11 = FUN_14000c660(&local_1e8,&local_228);
      if (iVar11 == 0) {
LAB_140024bae:
        bVar4 = true;
      }
      else {
        local_2f8 = (undefined8 *******)0x0;
        uStack_2f0 = 0;
        local_2e8 = 0;
        local_2e0 = 0;
        FUN_140003b50(&local_2f8,L".mp3",4);
        uVar31 = uVar30 | 0x180;
        local_2b8 = &local_2f8;
        if (7 < local_2e0) {
          local_2b8 = local_2f8;
        }
        local_2b0 = local_2e8;
        iVar11 = FUN_14000c660(&local_1e8,&local_2b8);
        if (iVar11 == 0) goto LAB_140024bae;
        local_368 = (undefined8 *******)0x0;
        uStack_360 = 0;
        local_358 = 0;
        uStack_350 = 0;
        FUN_140003b50(&local_368,L".ogg",4);
        uVar31 = uVar30 | 0x380;
        local_338 = &local_368;
        if (7 < uStack_350) {
          local_338 = local_368;
        }
        local_330 = local_358;
        iVar11 = FUN_14000c660(&local_1e8,&local_338);
        if (iVar11 == 0) goto LAB_140024bae;
        local_388 = (undefined8 *******)0x0;
        uStack_380 = 0;
        local_378 = 0;
        local_370 = 0;
        FUN_140003b50(&local_388,L".m4a",4);
        uVar31 = uVar30 | 0x780;
        local_2c8 = &local_388;
        if (7 < local_370) {
          local_2c8 = local_388;
        }
        local_2c0 = local_378;
        iVar11 = FUN_14000c660(&local_1e8,&local_2c8);
        if (iVar11 == 0) goto LAB_140024bae;
        bVar4 = false;
      }
      if (uVar31 >> 10 != 0) {
        uVar31 = uVar31 & 0xfffffbff;
        FUN_140002a40(&local_388);
      }
      if ((uVar31 >> 9 & 1) != 0) {
        uVar31 = uVar31 & 0xfffffdff;
        FUN_140002a40(&local_368);
      }
      if ((uVar31 >> 8 & 1) != 0) {
        uVar31 = uVar31 & 0xfffffeff;
        FUN_140002a40(&local_2f8);
      }
      if ((char)uVar31 < '\0') {
        uVar31 = uVar31 & 0xffffff7f;
        FUN_140002a40(&local_318);
      }
      if (bVar4) {
        if (puStack_1a8 == local_1a0) {
          FUN_14002b550(&local_1b0,puStack_1a8,&local_198);
        }
        else {
          FUN_1400034a0(puStack_1a8,&local_198);
          puStack_1a8 = puStack_1a8 + 4;
        }
      }
      FUN_140002a40(&local_1e8);
      FUN_140002a40(&local_198);
    } while (iVar10 != 0);
    param_1 = local_398;
    uVar30 = (uint)local_390;
  }
  bVar34 = false;
  bVar6 = false;
  bVar5 = false;
  bVar4 = false;
  FUN_140125cb8(&local_168);
  CMFCPropertyGridCtrl::SetCustomColors
            ((CMFCPropertyGridCtrl *)(param_1 + 0x1b0),0x1f1f1f,0xd6d6d6,0x383838,0xd6d6d6,0x1f1f1f,
             0xd6d6d6,0x424242);
  puVar14 = (undefined8 *)FUN_1400c0ae0();
  uVar35 = *puVar14;
  puVar14 = (undefined8 *)FUN_1400c0ae0(extraout_XMM0_Qa,local_348,0x1aa);
  SetBoolLabels(param_1 + 0x1b0,*puVar14,uVar35);
  LOCK();
  piVar1 = (int *)(local_348[0] + -8);
  iVar10 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar10 < 2) {
    (**(code **)(**(longlong **)(local_348[0] + -0x18) + 8))();
  }
  pppppppuVar25 = local_2b8 + -3;
  LOCK();
  pppppppuVar21 = local_2b8 + -1;
  iVar10 = *(int *)pppppppuVar21;
  *(int *)pppppppuVar21 = *(int *)pppppppuVar21 + -1;
  UNLOCK();
  if (iVar10 < 2) {
    (*(code *)(**pppppppuVar25)[1])();
  }
  lVar32 = FUN_1400f3188(0x160);
  uVar18 = 0;
  local_410 = lVar32;
  if (lVar32 != 0) {
    uVar35 = FUN_1402d2e00(lVar32,0,0x160);
    uVar35 = FUN_1400c0ae0(uVar35,&local_228,0x1ac);
    uVar31 = uVar31 | 0x800;
    uVar18 = FUN_1401161ec(lVar32,uVar35,0,0);
  }
  local_3e0 = uVar18;
  if (uVar31 >> 0xb != 0) {
    uVar31 = uVar31 & 0xfffff7ff;
    pppppppuVar25 = local_228 + -3;
    LOCK();
    pppppppuVar21 = local_228 + -1;
    iVar10 = *(int *)pppppppuVar21;
    *(int *)pppppppuVar21 = *(int *)pppppppuVar21 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(**pppppppuVar25)[1])();
    }
  }
  lVar32 = FUN_1400f3188(0x160);
  ppppppuVar19 = (undefined8 ******)0x0;
  local_410 = lVar32;
  if (lVar32 != 0) {
    uVar35 = FUN_1402d2e00(lVar32,0,0x160);
    uVar35 = FUN_1400c0ae0(uVar35,&local_218,0x1ad);
    uVar31 = uVar31 | 0x1000;
    ppppppuVar19 = (undefined8 ******)FUN_1401161ec(lVar32,uVar35,0,0);
  }
  local_2b8 = (undefined8 *******)ppppppuVar19;
  if (uVar31 >> 0xc != 0) {
    uVar31 = uVar31 & 0xffffefff;
    pppppppuVar25 = local_218 + -3;
    LOCK();
    pppppppuVar21 = local_218 + -1;
    iVar10 = *(int *)pppppppuVar21;
    *(int *)pppppppuVar21 = *(int *)pppppppuVar21 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(**pppppppuVar25)[1])();
    }
  }
  lVar32 = FUN_1400f3188(0x160);
  local_410 = lVar32;
  if (lVar32 == 0) {
    local_338 = (undefined8 *******)0x0;
  }
  else {
    uVar35 = FUN_1402d2e00(lVar32,0,0x160);
    uVar35 = FUN_1400c0ae0(uVar35,&local_2a8,0x1ae);
    uVar31 = uVar31 | 0x2000;
    local_338 = (undefined8 *******)FUN_1401161ec(lVar32,uVar35,0,0);
  }
  if (uVar31 >> 0xd != 0) {
    uVar31 = uVar31 & 0xffffdfff;
    LOCK();
    pppppppuVar21 = local_2a8 + -1;
    iVar10 = *(int *)pppppppuVar21;
    *(int *)pppppppuVar21 = *(int *)pppppppuVar21 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_2a8[-3])[1])();
    }
  }
  lVar32 = FUN_1400f3188(0x160);
  ppppppuVar19 = (undefined8 ******)0x0;
  local_410 = lVar32;
  if (lVar32 != 0) {
    uVar35 = FUN_1402d2e00(lVar32,0,0x160);
    uVar35 = FUN_1400c0ae0(uVar35,&local_298,0x1af);
    uVar31 = uVar31 | 0x4000;
    ppppppuVar19 = (undefined8 ******)FUN_1401161ec(lVar32,uVar35,0,1);
  }
  local_2c8 = (undefined8 *******)ppppppuVar19;
  if (uVar31 >> 0xe != 0) {
    uVar31 = uVar31 & 0xffffbfff;
    LOCK();
    pppppppuVar21 = local_298 + -1;
    iVar10 = *(int *)pppppppuVar21;
    *(int *)pppppppuVar21 = *(int *)pppppppuVar21 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_298[-3])[1])();
    }
  }
  lVar32 = FUN_1400f3188(0x160);
  local_410 = lVar32;
  if (lVar32 == 0) {
    local_390 = 0;
  }
  else {
    uVar35 = FUN_1402d2e00(lVar32,0,0x160);
    uVar35 = FUN_1400c0ae0(uVar35,&local_248,0x1b0);
    uVar31 = uVar31 | 0x8000;
    local_390 = FUN_1401161ec(lVar32,uVar35,0,0);
  }
  if (uVar31 >> 0xf != 0) {
    uVar31 = uVar31 & 0xffff7fff;
    pppppppuVar25 = local_248 + -3;
    LOCK();
    pppppppuVar21 = local_248 + -1;
    iVar10 = *(int *)pppppppuVar21;
    *(int *)pppppppuVar21 = *(int *)pppppppuVar21 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(**pppppppuVar25)[1])();
    }
  }
  lVar32 = FUN_1400f3188(0x160);
  local_328 = 0;
  local_410 = lVar32;
  if (lVar32 != 0) {
    uVar35 = FUN_1402d2e00(lVar32,0,0x160);
    uVar35 = FUN_1400c0ae0(uVar35,&local_238,0x1b1);
    uVar31 = uVar31 | 0x10000;
    local_328 = FUN_1401161ec(lVar32,uVar35,0,0);
  }
  if (uVar31 >> 0x10 != 0) {
    uVar31 = uVar31 & 0xfffeffff;
    pppppppuVar25 = local_238 + -3;
    LOCK();
    pppppppuVar21 = local_238 + -1;
    iVar10 = *(int *)pppppppuVar21;
    *(int *)pppppppuVar21 = *(int *)pppppppuVar21 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(**pppppppuVar25)[1])();
    }
  }
  lVar32 = FUN_1400f3188(0x160);
  local_410 = lVar32;
  if (lVar32 == 0) {
    local_348[0] = 0;
  }
  else {
    FUN_1402d2e00(lVar32,0,0x160);
    plVar15 = (longlong *)FUN_140101490();
    if (plVar15 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
      FUN_140005e10(0x80004005);
    }
    local_320 = (**(code **)(*plVar15 + 0x18))(plVar15);
    local_320 = local_320 + 0x18;
    FUN_140005a10(&local_320,L"Internals",9);
    uVar31 = uVar31 | 0x20000;
    local_348[0] = FUN_1401161ec(lVar32,&local_320,0,0);
  }
  if (uVar31 >> 0x11 != 0) {
    uVar31 = uVar31 & 0xfffdffff;
    LOCK();
    piVar1 = (int *)(local_320 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_320 + -0x18) + 8))();
    }
  }
  lVar32 = FUN_1400f3188(0x160);
  local_410 = lVar32;
  if (lVar32 == 0) {
    uVar35 = 0;
  }
  else {
    uVar35 = FUN_1402d2e00(lVar32,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_3d8,0x1ca);
    uVar35 = *puVar14;
    puVar14 = (undefined8 *)(*(longlong *)(local_3c8 + 0x7e60) + 0x100);
    if (7 < *(ulonglong *)(*(longlong *)(local_3c8 + 0x7e60) + 0x118)) {
      puVar14 = (undefined8 *)*puVar14;
    }
    local_3b8 = (undefined8 *******)CONCAT62(local_3b8._2_6_,8);
    local_3b0 = Ordinal_2(puVar14);
    if ((local_3b0 == 0) && (puVar14 != (undefined8 *)0x0)) {
                    /* WARNING: Subroutine does not return */
      FUN_14029d830(0x8007000e);
    }
    uVar36 = COleVariant(&local_400,&local_3b8);
    uVar36 = FUN_1400c0ae0(uVar36,&local_408,0x1b2);
    uVar31 = uVar31 | 0x3c0000;
    uVar35 = FUN_140116070(lVar32,uVar36,&local_400,uVar35);
    param_1 = local_398;
  }
  *(undefined8 *)(param_1 + 0x868) = uVar35;
  if (uVar31 >> 0x15 != 0) {
    uVar31 = uVar31 & 0xffdfffff;
    LOCK();
    piVar1 = (int *)(CONCAT44(uStack_404,local_408) + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(CONCAT44(uStack_404,local_408) + -0x18) + 8))();
    }
  }
  if ((uVar31 >> 0x14 & 1) != 0) {
    uVar31 = uVar31 & 0xffefffff;
    Ordinal_9(&local_400);
  }
  if ((uVar31 >> 0x13 & 1) != 0) {
    uVar31 = uVar31 & 0xfff7ffff;
    Ordinal_9(&local_3b8);
  }
  if ((uVar31 >> 0x12 & 1) != 0) {
    uVar31 = uVar31 & 0xfffbffff;
    LOCK();
    pppppppuVar21 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar21;
    *(int *)pppppppuVar21 = *(int *)pppppppuVar21 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
    }
  }
  uVar18 = local_3e0;
  FUN_140116a54(local_3e0,*(undefined8 *)(param_1 + 0x868));
  lVar32 = FUN_1400f3188(0x160);
  uVar35 = 0;
  local_410 = lVar32;
  if (lVar32 != 0) {
    uVar35 = FUN_1402d2e00(lVar32,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_408,0x1cb);
    uVar35 = *puVar14;
    puVar14 = (undefined8 *)(*(longlong *)(local_3c8 + 0x7e60) + 0x10);
    if (7 < *(ulonglong *)(*(longlong *)(local_3c8 + 0x7e60) + 0x28)) {
      puVar14 = (undefined8 *)*puVar14;
    }
    local_3b8 = (undefined8 *******)CONCAT62(local_3b8._2_6_,8);
    local_3b0 = Ordinal_2(puVar14);
    if ((local_3b0 == 0) && (puVar14 != (undefined8 *)0x0)) {
                    /* WARNING: Subroutine does not return */
      FUN_14029d830(0x8007000e);
    }
    uVar36 = COleVariant(&local_400,&local_3b8);
    uVar36 = FUN_1400c0ae0(uVar36,&local_3d8,0x1b3);
    uVar31 = uVar31 | 0x3c00000;
    uVar35 = FUN_140116070(lVar32,uVar36,&local_400,uVar35);
    uVar18 = local_3e0;
    param_1 = local_398;
  }
  *(undefined8 *)(param_1 + 0x870) = uVar35;
  if (uVar31 >> 0x19 != 0) {
    uVar31 = uVar31 & 0xfdffffff;
    LOCK();
    pppppppuVar21 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar21;
    *(int *)pppppppuVar21 = *(int *)pppppppuVar21 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
    }
  }
  if ((uVar31 >> 0x18 & 1) != 0) {
    uVar31 = uVar31 & 0xfeffffff;
    Ordinal_9(&local_400);
  }
  if ((uVar31 >> 0x17 & 1) != 0) {
    uVar31 = uVar31 & 0xff7fffff;
    Ordinal_9(&local_3b8);
  }
  if ((uVar31 >> 0x16 & 1) != 0) {
    uVar31 = uVar31 & 0xffbfffff;
    LOCK();
    piVar1 = (int *)(CONCAT44(uStack_404,local_408) + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(CONCAT44(uStack_404,local_408) + -0x18) + 8))();
    }
  }
  FUN_140116a54(uVar18,*(undefined8 *)(param_1 + 0x870));
  lVar32 = FUN_1400f3188(0x160);
  uVar35 = 0;
  local_410 = lVar32;
  if (lVar32 != 0) {
    uVar35 = FUN_1402d2e00(lVar32,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_408,0x233);
    uVar35 = *puVar14;
    puVar14 = (undefined8 *)(*(longlong *)(local_3c8 + 0x7e60) + 0x30);
    if (7 < *(ulonglong *)(*(longlong *)(local_3c8 + 0x7e60) + 0x48)) {
      puVar14 = (undefined8 *)*puVar14;
    }
    local_3b8 = (undefined8 *******)CONCAT62(local_3b8._2_6_,8);
    local_3b0 = Ordinal_2(puVar14);
    if ((local_3b0 == 0) && (puVar14 != (undefined8 *)0x0)) {
                    /* WARNING: Subroutine does not return */
      FUN_14029d830(0x8007000e);
    }
    uVar36 = COleVariant(&local_400,&local_3b8);
    uVar36 = FUN_1400c0ae0(uVar36,&local_3d8,0x232);
    uVar31 = uVar31 | 0x3c000000;
    uVar35 = FUN_140116070(lVar32,uVar36,&local_400,uVar35);
    uVar18 = local_3e0;
    param_1 = local_398;
  }
  *(undefined8 *)(param_1 + 0x878) = uVar35;
  if (uVar31 >> 0x1d != 0) {
    uVar31 = uVar31 & 0xdfffffff;
    LOCK();
    pppppppuVar21 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar21;
    *(int *)pppppppuVar21 = *(int *)pppppppuVar21 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
    }
  }
  if ((uVar31 >> 0x1c & 1) != 0) {
    uVar31 = uVar31 & 0xefffffff;
    Ordinal_9(&local_400);
  }
  if ((uVar31 >> 0x1b & 1) != 0) {
    uVar31 = uVar31 & 0xf7ffffff;
    Ordinal_9(&local_3b8);
  }
  if ((uVar31 >> 0x1a & 1) != 0) {
    uVar31 = uVar31 & 0xfbffffff;
    LOCK();
    piVar1 = (int *)(CONCAT44(uStack_404,local_408) + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(CONCAT44(uStack_404,local_408) + -0x18) + 8))();
    }
  }
  FUN_140116a54(uVar18,*(undefined8 *)(param_1 + 0x878));
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  uVar35 = 0;
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 != (undefined8 ******)0x0) {
    uVar35 = FUN_1402d2e00(ppppppuVar19,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_410,0x1cc);
    uVar35 = *puVar14;
    puVar14 = (undefined8 *)(*(longlong *)(local_3c8 + 0x7e60) + 0x50);
    if (7 < *(ulonglong *)(*(longlong *)(local_3c8 + 0x7e60) + 0x68)) {
      puVar14 = (undefined8 *)*puVar14;
    }
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,8);
    lStack_3f8 = Ordinal_2(puVar14);
    if ((lStack_3f8 == 0) && (puVar14 != (undefined8 *)0x0)) {
                    /* WARNING: Subroutine does not return */
      FUN_14029d830(0x8007000e);
    }
    uVar31 = uVar31 | 0xc0000000;
    uVar36 = COleVariant(&local_1e8,&local_400);
    local_408 = 1;
    uVar36 = FUN_1400c0ae0(uVar36,&local_3d8,0x1b4);
    uVar30 = 3;
    local_408 = 3;
    uVar35 = FUN_140116070(ppppppuVar19,uVar36,&local_1e8,uVar35);
    uVar18 = local_3e0;
  }
  lVar32 = local_398;
  *(undefined8 *)(local_398 + 0x880) = uVar35;
  if ((uVar30 & 2) != 0) {
    uVar30 = uVar30 & 0xfffffffd;
    LOCK();
    pppppppuVar21 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar21;
    *(int *)pppppppuVar21 = *(int *)pppppppuVar21 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
    }
  }
  if ((uVar30 & 1) != 0) {
    uVar30 = uVar30 & 0xfffffffe;
    Ordinal_9(&local_1e8);
  }
  if ((int)uVar31 < 0) {
    uVar31 = uVar31 & 0x7fffffff;
    Ordinal_9(&local_400);
  }
  if ((uVar31 >> 0x1e & 1) != 0) {
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  FUN_140116a54(uVar18,*(undefined8 *)(lVar32 + 0x880));
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  uVar35 = 0;
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 != (undefined8 ******)0x0) {
    uVar35 = FUN_1402d2e00(ppppppuVar19,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_3d8,0x227);
    local_408 = uVar30 | 4;
    uVar35 = *puVar14;
    puVar14 = (undefined8 *)(*(longlong *)(local_3c8 + 0x7e60) + 0x70);
    if (7 < *(ulonglong *)(*(longlong *)(local_3c8 + 0x7e60) + 0x88)) {
      puVar14 = (undefined8 *)*puVar14;
    }
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,8);
    lStack_3f8 = Ordinal_2(puVar14);
    if ((lStack_3f8 == 0) && (puVar14 != (undefined8 *)0x0)) {
                    /* WARNING: Subroutine does not return */
      FUN_14029d830(0x8007000e);
    }
    local_408 = uVar30 | 0xc;
    uVar36 = COleVariant(&local_1e8,&local_400);
    local_408 = uVar30 | 0x1c;
    uVar36 = FUN_1400c0ae0(uVar36,&local_410,0x226);
    uVar30 = uVar30 | 0x3c;
    local_408 = uVar30;
    uVar35 = FUN_140116070(ppppppuVar19,uVar36,&local_1e8,uVar35);
    uVar18 = local_3e0;
    lVar32 = local_398;
  }
  *(undefined8 *)(lVar32 + 0x890) = uVar35;
  if ((uVar30 & 0x20) != 0) {
    uVar30 = uVar30 & 0xffffffdf;
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  if ((uVar30 & 0x10) != 0) {
    uVar30 = uVar30 & 0xffffffef;
    Ordinal_9(&local_1e8);
  }
  if ((uVar30 & 8) != 0) {
    uVar30 = uVar30 & 0xfffffff7;
    Ordinal_9(&local_400);
  }
  if ((uVar30 & 4) != 0) {
    uVar30 = uVar30 & 0xfffffffb;
    LOCK();
    pppppppuVar21 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar21;
    *(int *)pppppppuVar21 = *(int *)pppppppuVar21 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
    }
  }
  FUN_140116934(*(undefined8 *)(lVar32 + 0x890),L"POPS & ANIME",1);
  FUN_140116934(*(undefined8 *)(lVar32 + 0x890),L"niconico",1);
  FUN_140116934(*(undefined8 *)(lVar32 + 0x890),&DAT_1403495f8,1);
  FUN_140116934(*(undefined8 *)(lVar32 + 0x890),L"VARIETY",1);
  FUN_140116934(*(undefined8 *)(lVar32 + 0x890),L"ORIGINAL",1);
  *(undefined4 *)(*(longlong *)(lVar32 + 0x890) + 0x7c) = 1;
  FUN_140116a54(uVar18,*(undefined8 *)(lVar32 + 0x890));
  FUN_140116998(lVar32 + 0x1b0,uVar18,1);
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  uVar35 = 0;
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 != (undefined8 ******)0x0) {
    uVar35 = FUN_1402d2e00(ppppppuVar19,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_3d8,0x1cd);
    local_408 = uVar30 | 0x40;
    uVar35 = *puVar14;
    puVar14 = (undefined8 *)(*(longlong *)(local_3c8 + 0x7e60) + 0x90);
    if (7 < *(ulonglong *)(*(longlong *)(local_3c8 + 0x7e60) + 0xa8)) {
      puVar14 = (undefined8 *)*puVar14;
    }
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,8);
    lStack_3f8 = Ordinal_2(puVar14);
    if ((lStack_3f8 == 0) && (puVar14 != (undefined8 *)0x0)) {
                    /* WARNING: Subroutine does not return */
      FUN_14029d830(0x8007000e);
    }
    local_408 = uVar30 | 0xc0;
    uVar36 = COleVariant(&local_1e8,&local_400);
    local_408 = uVar30 | 0x1c0;
    uVar36 = FUN_1400c0ae0(uVar36,&local_410,0x1b5);
    uVar30 = uVar30 | 0x3c0;
    local_408 = uVar30;
    uVar35 = FUN_140116070(ppppppuVar19,uVar36,&local_1e8,uVar35);
    lVar32 = local_398;
  }
  *(undefined8 *)(lVar32 + 0x888) = uVar35;
  if ((uVar30 >> 9 & 1) != 0) {
    uVar30 = uVar30 & 0xfffffdff;
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  if ((uVar30 >> 8 & 1) != 0) {
    uVar30 = uVar30 & 0xfffffeff;
    Ordinal_9(&local_1e8);
  }
  if ((char)uVar30 < '\0') {
    uVar30 = uVar30 & 0xffffff7f;
    Ordinal_9(&local_400);
  }
  if ((uVar30 & 0x40) != 0) {
    uVar30 = uVar30 & 0xffffffbf;
    LOCK();
    pppppppuVar21 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar21;
    *(int *)pppppppuVar21 = *(int *)pppppppuVar21 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
    }
  }
  pppppppuVar21 = local_2b8;
  FUN_140116a54(local_2b8,*(undefined8 *)(lVar32 + 0x888));
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 == (undefined8 ******)0x0) {
    uVar35 = 0;
  }
  else {
    uVar35 = FUN_1402d2e00(ppppppuVar19,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_3d8,0x1ce);
    local_408 = uVar30 | 0x400;
    uVar35 = *puVar14;
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,8);
    lStack_3f8 = Ordinal_2(&DAT_14034796c);
    if (lStack_3f8 == 0) {
                    /* WARNING: Subroutine does not return */
      FUN_14029d830(0x8007000e);
    }
    local_408 = uVar30 | 0xc00;
    uVar36 = COleVariant(&local_1e8,&local_400);
    local_408 = uVar30 | 0x1c00;
    uVar36 = FUN_1400c0ae0(uVar36,&local_410,0x1b6);
    uVar30 = uVar30 | 0x3c00;
    local_408 = uVar30;
    uVar35 = FUN_140116070(ppppppuVar19,uVar36,&local_1e8,uVar35);
  }
  *(undefined8 *)(lVar32 + 0x898) = uVar35;
  if ((uVar30 >> 0xd & 1) != 0) {
    uVar30 = uVar30 & 0xffffdfff;
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  if ((uVar30 >> 0xc & 1) != 0) {
    uVar30 = uVar30 & 0xffffefff;
    Ordinal_9(&local_1e8);
  }
  if ((uVar30 >> 0xb & 1) != 0) {
    uVar30 = uVar30 & 0xfffff7ff;
    Ordinal_9(&local_400);
  }
  if ((uVar30 >> 10 & 1) != 0) {
    uVar30 = uVar30 & 0xfffffbff;
    LOCK();
    pppppppuVar25 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar25;
    *(int *)pppppppuVar25 = *(int *)pppppppuVar25 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
    }
  }
  *(undefined4 *)(*(longlong *)(lVar32 + 0x898) + 0x7c) = 0;
  FUN_140116a54(pppppppuVar21,*(undefined8 *)(lVar32 + 0x898));
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 == (undefined8 ******)0x0) {
    uVar35 = 0;
  }
  else {
    uVar35 = FUN_1402d2e00(ppppppuVar19,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_3d8,0x1cf);
    local_408 = uVar30 | 0x4000;
    uVar35 = *puVar14;
    puVar14 = (undefined8 *)(*(longlong *)(local_3c8 + 0x7e60) + 0xd8);
    if (7 < *(ulonglong *)(*(longlong *)(local_3c8 + 0x7e60) + 0xf0)) {
      puVar14 = (undefined8 *)*puVar14;
    }
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,8);
    lStack_3f8 = Ordinal_2(puVar14);
    if ((lStack_3f8 == 0) && (puVar14 != (undefined8 *)0x0)) {
                    /* WARNING: Subroutine does not return */
      FUN_14029d830(0x8007000e);
    }
    local_408 = uVar30 | 0xc000;
    uVar36 = COleVariant(&local_1e8,&local_400);
    local_408 = uVar30 | 0x1c000;
    uVar36 = FUN_1400c0ae0(uVar36,&local_410,0x1b7);
    uVar30 = uVar30 | 0x3c000;
    local_408 = uVar30;
    uVar35 = FUN_140116070(ppppppuVar19,uVar36,&local_1e8,uVar35);
    lVar32 = local_398;
  }
  *(undefined8 *)(lVar32 + 0x8a8) = uVar35;
  if ((uVar30 >> 0x11 & 1) != 0) {
    uVar30 = uVar30 & 0xfffdffff;
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  if ((uVar30 >> 0x10 & 1) != 0) {
    uVar30 = uVar30 & 0xfffeffff;
    Ordinal_9(&local_1e8);
  }
  if ((uVar30 >> 0xf & 1) != 0) {
    uVar30 = uVar30 & 0xffff7fff;
    Ordinal_9(&local_400);
  }
  if ((uVar30 >> 0xe & 1) != 0) {
    uVar30 = uVar30 & 0xffffbfff;
    LOCK();
    pppppppuVar25 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar25;
    *(int *)pppppppuVar25 = *(int *)pppppppuVar25 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
    }
  }
  FUN_140116a54(pppppppuVar21,*(undefined8 *)(lVar32 + 0x8a8));
  FUN_14011ef7c(*(undefined8 *)(lVar32 + 0x8a8),0,1);
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 == (undefined8 ******)0x0) {
    uVar35 = 0;
  }
  else {
    uVar35 = FUN_1402d2e00(ppppppuVar19,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_3d8,0x1d0);
    local_408 = uVar30 | 0x40000;
    uVar35 = *puVar14;
    puVar14 = (undefined8 *)(*(longlong *)(local_3c8 + 0x7e60) + 0xb8);
    if (7 < *(ulonglong *)(*(longlong *)(local_3c8 + 0x7e60) + 0xd0)) {
      puVar14 = (undefined8 *)*puVar14;
    }
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,8);
    lStack_3f8 = Ordinal_2(puVar14);
    if ((lStack_3f8 == 0) && (puVar14 != (undefined8 *)0x0)) {
                    /* WARNING: Subroutine does not return */
      FUN_14029d830(0x8007000e);
    }
    local_408 = uVar30 | 0xc0000;
    uVar36 = COleVariant(&local_1e8,&local_400);
    local_408 = uVar30 | 0x1c0000;
    uVar36 = FUN_1400c0ae0(uVar36,&local_410,0x1b8);
    uVar30 = uVar30 | 0x3c0000;
    local_408 = uVar30;
    uVar35 = FUN_140116070(ppppppuVar19,uVar36,&local_1e8,uVar35);
    lVar32 = local_398;
  }
  *(undefined8 *)(lVar32 + 0x8a0) = uVar35;
  if ((uVar30 >> 0x15 & 1) != 0) {
    uVar30 = uVar30 & 0xffdfffff;
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  if ((uVar30 >> 0x14 & 1) != 0) {
    uVar30 = uVar30 & 0xffefffff;
    Ordinal_9(&local_1e8);
  }
  if ((uVar30 >> 0x13 & 1) != 0) {
    uVar30 = uVar30 & 0xfff7ffff;
    Ordinal_9(&local_400);
  }
  if ((uVar30 >> 0x12 & 1) != 0) {
    uVar30 = uVar30 & 0xfffbffff;
    LOCK();
    pppppppuVar25 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar25;
    *(int *)pppppppuVar25 = *(int *)pppppppuVar25 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
    }
  }
  local_128[0] = (undefined *)&DAT_140347924;
  local_128[1] = &DAT_140347e88;
  local_128[2] = &DAT_140347e8c;
  local_128[3] = &DAT_140347e90;
  local_128[4] = &DAT_140349634;
  local_128[5] = &DAT_140349638;
  local_128[6] = &DAT_14034963c;
  local_128[7] = &DAT_140349640;
  local_128[8] = &DAT_140347e94;
  local_128[9] = &DAT_140349648;
  local_128[10] = &DAT_140349650;
  local_128[0xb] = &DAT_140349654;
  local_128[0xc] = &DAT_14034965c;
  local_128[0xd] = &DAT_140349668;
  local_128[0xe] = &DAT_140349670;
  local_128[0xf] = &DAT_140349678;
  local_128[0x10] = &DAT_140347e98;
  local_128[0x11] = &DAT_140349680;
  local_128[0x12] = &DAT_140349688;
  local_128[0x13] = &DAT_140349690;
  local_128[0x14] = &DAT_140349698;
  local_128[0x15] = &DAT_1403496a0;
  local_128[0x16] = &DAT_1403496a8;
  local_128[0x17] = &DAT_1403496b0;
  local_128[0x18] = &DAT_140347ea0;
  ppuVar29 = local_128;
  do {
    FUN_140116934(*(undefined8 *)(lVar32 + 0x8a0),*ppuVar29,1);
    ppuVar29 = ppuVar29 + 1;
  } while (ppuVar29 != local_128 + 0x19);
  *(undefined4 *)(*(longlong *)(lVar32 + 0x8a0) + 0x7c) = 1;
  FUN_140116a54(pppppppuVar21,*(undefined8 *)(lVar32 + 0x8a0));
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  uVar35 = 0;
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 != (undefined8 ******)0x0) {
    uVar35 = FUN_1402d2e00(ppppppuVar19,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_3d8,0x1d1);
    uVar35 = *puVar14;
    lStack_3f8 = *(longlong *)(*(longlong *)(local_3c8 + 0x7e60) + 0xf8);
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,5);
    local_408 = uVar30 | 0xc00000;
    uVar36 = COleVariant(&local_1e8,&local_400);
    local_408 = uVar30 | 0x1c00000;
    uVar36 = FUN_1400c0ae0(uVar36,&local_410,0x1b9);
    uVar30 = uVar30 | 0x3c00000;
    local_408 = uVar30;
    uVar35 = FUN_140116070(ppppppuVar19,uVar36,&local_1e8,uVar35);
  }
  *(undefined8 *)(lVar32 + 0x8b0) = uVar35;
  if ((uVar30 >> 0x19 & 1) != 0) {
    uVar30 = uVar30 & 0xfdffffff;
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  if ((uVar30 >> 0x18 & 1) != 0) {
    uVar30 = uVar30 & 0xfeffffff;
    Ordinal_9(&local_1e8);
  }
  if ((uVar30 >> 0x17 & 1) != 0) {
    uVar30 = uVar30 & 0xff7fffff;
    Ordinal_9(&local_400);
  }
  if ((uVar30 >> 0x16 & 1) != 0) {
    uVar30 = uVar30 & 0xffbfffff;
    LOCK();
    pppppppuVar25 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar25;
    *(int *)pppppppuVar25 = *(int *)pppppppuVar25 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
    }
  }
  FUN_140116a54(pppppppuVar21,*(undefined8 *)(lVar32 + 0x8b0));
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  uVar35 = 0;
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 != (undefined8 ******)0x0) {
    uVar35 = FUN_1402d2e00(ppppppuVar19,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_3d8,0x1d2);
    uVar35 = *puVar14;
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,0x16);
    lStack_3f8 = CONCAT44(lStack_3f8._4_4_,
                          *(undefined4 *)(*(longlong *)(local_3c8 + 0x7e60) + 0x228));
    local_408 = uVar30 | 0xc000000;
    uVar36 = COleVariant(&local_1e8,&local_400);
    local_408 = uVar30 | 0x1c000000;
    uVar36 = FUN_1400c0ae0(uVar36,&local_410,0x1ba);
    uVar30 = uVar30 | 0x3c000000;
    local_408 = uVar30;
    uVar35 = FUN_140116070(ppppppuVar19,uVar36,&local_1e8,uVar35);
  }
  *(undefined8 *)(lVar32 + 0x8b8) = uVar35;
  if ((uVar30 >> 0x1d & 1) != 0) {
    uVar30 = uVar30 & 0xdfffffff;
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  if ((uVar30 >> 0x1c & 1) != 0) {
    uVar30 = uVar30 & 0xefffffff;
    Ordinal_9(&local_1e8);
  }
  if ((uVar30 >> 0x1b & 1) != 0) {
    uVar30 = uVar30 & 0xf7ffffff;
    Ordinal_9(&local_400);
  }
  if ((uVar30 >> 0x1a & 1) != 0) {
    uVar30 = uVar30 & 0xfbffffff;
    LOCK();
    pppppppuVar25 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar25;
    *(int *)pppppppuVar25 = *(int *)pppppppuVar25 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
    }
  }
  FUN_140116a54(pppppppuVar21,*(undefined8 *)(lVar32 + 0x8b8));
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 == (undefined8 ******)0x0) {
    uVar35 = 0;
    uVar31 = local_2d8;
  }
  else {
    uVar35 = FUN_1402d2e00(ppppppuVar19,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_3d8,0x1d3);
    uVar35 = *puVar14;
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,0xb);
    lStack_3f8 = CONCAT62(lStack_3f8._2_6_,
                          -(ushort)(*(char *)(*(longlong *)(local_3c8 + 0x7e60) + 0x238) != '\0'));
    uVar30 = uVar30 | 0xc0000000;
    local_408 = uVar30;
    uVar36 = COleVariant(&local_1e8,&local_400);
    local_3e0._0_4_ = 1;
    uVar36 = FUN_1400c0ae0(uVar36,&local_410,0x1bb);
    local_3e0 = CONCAT44(local_3e0._4_4_,3);
    uVar35 = FUN_140116070(ppppppuVar19,uVar36,&local_1e8,uVar35);
    uVar31 = 3;
  }
  *(undefined8 *)(local_398 + 0x8c0) = uVar35;
  if ((uVar31 & 2) != 0) {
    uVar31 = uVar31 & 0xfffffffd;
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  if ((uVar31 & 1) != 0) {
    uVar31 = uVar31 & 0xfffffffe;
    Ordinal_9(&local_1e8);
  }
  if ((int)uVar30 < 0) {
    uVar30 = uVar30 & 0x7fffffff;
    Ordinal_9(&local_400);
  }
  if ((uVar30 >> 0x1e & 1) != 0) {
    LOCK();
    pppppppuVar25 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar25;
    *(int *)pppppppuVar25 = *(int *)pppppppuVar25 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
    }
  }
  lVar32 = local_398;
  FUN_140116a54(pppppppuVar21,*(undefined8 *)(local_398 + 0x8c0));
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  uVar35 = 0;
  uVar30 = uVar31;
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 != (undefined8 ******)0x0) {
    uVar35 = FUN_1402d2e00(ppppppuVar19,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_3d8,0x1d4);
    uVar35 = *puVar14;
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,0xb);
    lStack_3f8 = CONCAT62(lStack_3f8._2_6_,
                          -(ushort)(*(char *)(*(longlong *)(local_3c8 + 0x7e60) + 0x23a) != '\0'));
    local_3e0 = CONCAT44(local_3e0._4_4_,uVar31) | 0xc;
    uVar36 = COleVariant(&local_1e8,&local_400);
    local_3e0 = CONCAT44(local_3e0._4_4_,uVar31) | 0x1c;
    uVar36 = FUN_1400c0ae0(uVar36,&local_410,0x1bc);
    uVar30 = uVar31 | 0x3c;
    local_3e0 = CONCAT44(local_3e0._4_4_,uVar31) | 0x3c;
    uVar35 = FUN_140116070(ppppppuVar19,uVar36,&local_1e8,uVar35);
  }
  *(undefined8 *)(lVar32 + 0x8d0) = uVar35;
  if ((uVar30 & 0x20) != 0) {
    uVar30 = uVar30 & 0xffffffdf;
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  if ((uVar30 & 0x10) != 0) {
    uVar30 = uVar30 & 0xffffffef;
    Ordinal_9(&local_1e8);
  }
  if ((uVar30 & 8) != 0) {
    uVar30 = uVar30 & 0xfffffff7;
    Ordinal_9(&local_400);
  }
  if ((uVar30 & 4) != 0) {
    uVar30 = uVar30 & 0xfffffffb;
    LOCK();
    pppppppuVar25 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar25;
    *(int *)pppppppuVar25 = *(int *)pppppppuVar25 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
    }
  }
  FUN_140116a54(pppppppuVar21,*(undefined8 *)(lVar32 + 0x8d0));
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  uVar35 = 0;
  uVar31 = uVar30;
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 != (undefined8 ******)0x0) {
    uVar35 = FUN_1402d2e00(ppppppuVar19,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_3d8,0x1d5);
    uVar35 = *puVar14;
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,0xb);
    lStack_3f8 = CONCAT62(lStack_3f8._2_6_,
                          -(ushort)(*(char *)(*(longlong *)(local_3c8 + 0x7e60) + 0x239) != '\0'));
    local_3e0 = CONCAT44(local_3e0._4_4_,uVar30) | 0xc0;
    uVar36 = COleVariant(&local_1e8,&local_400);
    local_3e0 = CONCAT44(local_3e0._4_4_,uVar30) | 0x1c0;
    uVar36 = FUN_1400c0ae0(uVar36,&local_410,0x1bd);
    uVar31 = uVar30 | 0x3c0;
    local_3e0 = CONCAT44(local_3e0._4_4_,uVar30) | 0x3c0;
    uVar35 = FUN_140116070(ppppppuVar19,uVar36,&local_1e8,uVar35);
  }
  *(undefined8 *)(lVar32 + 0x8c8) = uVar35;
  if ((uVar31 >> 9 & 1) != 0) {
    uVar31 = uVar31 & 0xfffffdff;
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  if ((uVar31 >> 8 & 1) != 0) {
    uVar31 = uVar31 & 0xfffffeff;
    Ordinal_9(&local_1e8);
  }
  if ((char)uVar31 < '\0') {
    uVar31 = uVar31 & 0xffffff7f;
    Ordinal_9(&local_400);
  }
  if ((uVar31 & 0x40) != 0) {
    uVar31 = uVar31 & 0xffffffbf;
    LOCK();
    pppppppuVar25 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar25;
    *(int *)pppppppuVar25 = *(int *)pppppppuVar25 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
    }
  }
  FUN_140116a54(pppppppuVar21,*(undefined8 *)(lVar32 + 0x8c8));
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  uVar35 = 0;
  uVar30 = uVar31;
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 != (undefined8 ******)0x0) {
    uVar35 = FUN_1402d2e00(ppppppuVar19,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_3d8,0x200);
    uVar35 = *puVar14;
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,0xb);
    lStack_3f8 = CONCAT62(lStack_3f8._2_6_,
                          -(ushort)(*(char *)(*(longlong *)(local_3c8 + 0x7e60) + 0x23b) != '\0'));
    local_3e0 = CONCAT44(local_3e0._4_4_,uVar31) | 0xc00;
    uVar36 = COleVariant(&local_1e8,&local_400);
    local_3e0 = CONCAT44(local_3e0._4_4_,uVar31) | 0x1c00;
    uVar36 = FUN_1400c0ae0(uVar36,&local_410,0x1ff);
    uVar30 = uVar31 | 0x3c00;
    local_3e0 = CONCAT44(local_3e0._4_4_,uVar31) | 0x3c00;
    uVar35 = FUN_140116070(ppppppuVar19,uVar36,&local_1e8,uVar35);
  }
  *(undefined8 *)(lVar32 + 0x8d8) = uVar35;
  if ((uVar30 >> 0xd & 1) != 0) {
    uVar30 = uVar30 & 0xffffdfff;
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  if ((uVar30 >> 0xc & 1) != 0) {
    uVar30 = uVar30 & 0xffffefff;
    Ordinal_9(&local_1e8);
  }
  if ((uVar30 >> 0xb & 1) != 0) {
    uVar30 = uVar30 & 0xfffff7ff;
    Ordinal_9(&local_400);
  }
  if ((uVar30 >> 10 & 1) != 0) {
    uVar30 = uVar30 & 0xfffffbff;
    LOCK();
    pppppppuVar25 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar25;
    *(int *)pppppppuVar25 = *(int *)pppppppuVar25 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
    }
  }
  FUN_140116a54(pppppppuVar21,*(undefined8 *)(lVar32 + 0x8d8));
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  uVar35 = 0;
  uVar31 = uVar30;
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 != (undefined8 ******)0x0) {
    uVar35 = FUN_1402d2e00(ppppppuVar19,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_3d8,0x24c);
    uVar35 = *puVar14;
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,0xb);
    lStack_3f8 = CONCAT62(lStack_3f8._2_6_,
                          -(ushort)(*(char *)(*(longlong *)(local_3c8 + 0x7e60) + 0xc) != '\0'));
    local_3e0 = CONCAT44(local_3e0._4_4_,uVar30) | 0xc000;
    uVar36 = COleVariant(&local_1e8,&local_400);
    local_3e0 = CONCAT44(local_3e0._4_4_,uVar30) | 0x1c000;
    uVar36 = FUN_1400c0ae0(uVar36,&local_410,0x24b);
    uVar31 = uVar30 | 0x3c000;
    local_3e0 = CONCAT44(local_3e0._4_4_,uVar30) | 0x3c000;
    uVar35 = FUN_140116070(ppppppuVar19,uVar36,&local_1e8,uVar35);
  }
  *(undefined8 *)(lVar32 + 0x8e8) = uVar35;
  if ((uVar31 >> 0x11 & 1) != 0) {
    uVar31 = uVar31 & 0xfffdffff;
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  if ((uVar31 >> 0x10 & 1) != 0) {
    uVar31 = uVar31 & 0xfffeffff;
    Ordinal_9(&local_1e8);
  }
  if ((uVar31 >> 0xf & 1) != 0) {
    uVar31 = uVar31 & 0xffff7fff;
    Ordinal_9(&local_400);
  }
  if ((uVar31 >> 0xe & 1) != 0) {
    uVar31 = uVar31 & 0xffffbfff;
    LOCK();
    pppppppuVar25 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar25;
    *(int *)pppppppuVar25 = *(int *)pppppppuVar25 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
    }
  }
  FUN_140116a54(pppppppuVar21,*(undefined8 *)(lVar32 + 0x8e8));
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 == (undefined8 ******)0x0) {
    uVar35 = 0;
  }
  else {
    FUN_1402d2e00(ppppppuVar19,0,0x160);
    lStack_3f8 = *(longlong *)(*(longlong *)(local_3c8 + 0x7e60) + 0x230);
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,5);
    local_3e0 = CONCAT44(local_3e0._4_4_,uVar31) | 0x40000;
    uVar35 = COleVariant(&local_1e8,&local_400);
    local_3e0 = CONCAT44(local_3e0._4_4_,uVar31) | 0xc0000;
    uVar35 = FUN_1400c0ae0(uVar35,&local_410,0x1fe);
    local_3e0 = CONCAT44(local_3e0._4_4_,uVar31) | 0x1c0000;
    uVar35 = FUN_140116070(ppppppuVar19,uVar35,&local_1e8,&DAT_14034796c);
    uVar31 = uVar31 | 0x1c0000;
  }
  *(undefined8 *)(lVar32 + 0x8e0) = uVar35;
  if ((uVar31 >> 0x14 & 1) != 0) {
    uVar31 = uVar31 & 0xffefffff;
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  if ((uVar31 >> 0x13 & 1) != 0) {
    uVar31 = uVar31 & 0xfff7ffff;
    Ordinal_9(&local_1e8);
  }
  if ((uVar31 >> 0x12 & 1) != 0) {
    uVar31 = uVar31 & 0xfffbffff;
    Ordinal_9(&local_400);
  }
  FUN_140116a54(pppppppuVar21,*(undefined8 *)(lVar32 + 0x8e0));
  FUN_140116998(lVar32 + 0x1b0,pppppppuVar21,1);
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 == (undefined8 ******)0x0) {
    uVar35 = 0;
  }
  else {
    uVar35 = FUN_1402d2e00(ppppppuVar19,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_3d8,0x1d6);
    local_3e0 = CONCAT44(local_3e0._4_4_,uVar31) | 0x200000;
    uVar35 = *puVar14;
    puVar14 = (undefined8 *)(*(longlong *)(local_3c8 + 0x7e60) + 0x120);
    if (7 < *(ulonglong *)(*(longlong *)(local_3c8 + 0x7e60) + 0x138)) {
      puVar14 = (undefined8 *)*puVar14;
    }
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,8);
    lStack_3f8 = Ordinal_2(puVar14);
    if ((lStack_3f8 == 0) && (puVar14 != (undefined8 *)0x0)) {
                    /* WARNING: Subroutine does not return */
      FUN_14029d830(0x8007000e);
    }
    local_3e0 = CONCAT44(local_3e0._4_4_,uVar31) | 0x600000;
    uVar36 = COleVariant(&local_1e8,&local_400);
    local_3e0 = CONCAT44(local_3e0._4_4_,uVar31) | 0xe00000;
    uVar36 = FUN_1400c0ae0(uVar36,&local_410,0x1be);
    local_3e0 = CONCAT44(local_3e0._4_4_,uVar31) | 0x1e00000;
    uVar35 = FUN_140116070(ppppppuVar19,uVar36,&local_1e8,uVar35);
    uVar31 = uVar31 | 0x1e00000;
  }
  lVar32 = local_398;
  *(undefined8 *)(local_398 + 0x8f0) = uVar35;
  if ((uVar31 >> 0x18 & 1) != 0) {
    uVar31 = uVar31 & 0xfeffffff;
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  if ((uVar31 >> 0x17 & 1) != 0) {
    uVar31 = uVar31 & 0xff7fffff;
    Ordinal_9(&local_1e8);
  }
  if ((uVar31 >> 0x16 & 1) != 0) {
    uVar31 = uVar31 & 0xffbfffff;
    Ordinal_9(&local_400);
  }
  pppppppuVar21 = local_338;
  puVar14 = local_1b0;
  puVar7 = puStack_1a8;
  if ((uVar31 >> 0x15 & 1) != 0) {
    uVar31 = uVar31 & 0xffdfffff;
    LOCK();
    pppppppuVar21 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar21;
    *(int *)pppppppuVar21 = *(int *)pppppppuVar21 + -1;
    UNLOCK();
    pppppppuVar21 = local_338;
    puVar14 = local_1b0;
    puVar7 = puStack_1a8;
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
      pppppppuVar21 = local_338;
      puVar14 = local_1b0;
      puVar7 = puStack_1a8;
    }
  }
  for (; puVar8 = puStack_1a8, local_338 = pppppppuVar21, puVar14 != puStack_1a8;
      puVar14 = puVar14 + 4) {
    puVar26 = puVar14;
    if (7 < (ulonglong)puVar14[3]) {
      puVar26 = (undefined8 *)*puVar14;
    }
    puStack_1a8 = puVar7;
    FUN_140116934(*(undefined8 *)(lVar32 + 0x8f0),puVar26,1);
    pppppppuVar21 = local_338;
    puVar7 = puStack_1a8;
    puStack_1a8 = puVar8;
  }
  puStack_1a8 = puVar7;
  FUN_140116a54(pppppppuVar21,*(undefined8 *)(lVar32 + 0x8f0));
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  uVar35 = 0;
  uVar30 = uVar31;
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 != (undefined8 ******)0x0) {
    uVar35 = FUN_1402d2e00(ppppppuVar19,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_3d8,0x1d7);
    uVar35 = *puVar14;
    lStack_3f8 = *(longlong *)(*(longlong *)(local_3c8 + 0x7e60) + 0x140);
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,5);
    local_3e0 = CONCAT44(local_3e0._4_4_,uVar31) | 0x6000000;
    uVar36 = COleVariant(&local_1e8,&local_400);
    local_3e0 = CONCAT44(local_3e0._4_4_,uVar31) | 0xe000000;
    uVar36 = FUN_1400c0ae0(uVar36,&local_410,0x1bf);
    uVar30 = uVar31 | 0x1e000000;
    local_3e0 = CONCAT44(local_3e0._4_4_,uVar31) | 0x1e000000;
    uVar35 = FUN_140116070(ppppppuVar19,uVar36,&local_1e8,uVar35);
    pppppppuVar21 = local_338;
  }
  *(undefined8 *)(lVar32 + 0x8f8) = uVar35;
  if ((uVar30 >> 0x1c & 1) != 0) {
    uVar30 = uVar30 & 0xefffffff;
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  if ((uVar30 >> 0x1b & 1) != 0) {
    uVar30 = uVar30 & 0xf7ffffff;
    Ordinal_9(&local_1e8);
  }
  if ((uVar30 >> 0x1a & 1) != 0) {
    uVar30 = uVar30 & 0xfbffffff;
    Ordinal_9(&local_400);
  }
  if ((uVar30 >> 0x19 & 1) != 0) {
    uVar30 = uVar30 & 0xfdffffff;
    LOCK();
    pppppppuVar25 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar25;
    *(int *)pppppppuVar25 = *(int *)pppppppuVar25 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
    }
  }
  uVar35 = FUN_140116a54(pppppppuVar21,*(undefined8 *)(lVar32 + 0x8f8));
  uVar35 = FUN_1400c0ae0(uVar35,&local_410,0x1da);
  pppppppuVar21 = local_2c8;
  FUN_14002b8e0(local_2c8 + 0x15,uVar35);
  LOCK();
  piVar1 = (int *)(local_410 + -8);
  iVar10 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar10 < 2) {
    (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
  }
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  bVar33 = ppppppuVar19 != (undefined8 ******)0x0;
  uVar35 = 0;
  uVar31 = uVar30;
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (bVar33) {
    uVar35 = FUN_1402d2e00(ppppppuVar19,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_3d8,0x1d8);
    uVar35 = *puVar14;
    lStack_3f8 = *(longlong *)(*(longlong *)(local_3c8 + 0x7e60) + 0x148);
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,5);
    local_3e0 = CONCAT44(local_3e0._4_4_,uVar30) | 0x60000000;
    uVar36 = COleVariant(&local_1e8,&local_400);
    uVar31 = uVar30 | 0xe0000000;
    local_3e0 = CONCAT44(local_3e0._4_4_,uVar30) | 0xe0000000;
    uVar36 = FUN_1400c0ae0(uVar36,&local_410,0x1c0);
    uVar35 = FUN_140116070(ppppppuVar19,uVar36,&local_1e8,uVar35);
    pppppppuVar21 = local_2c8;
  }
  uVar30 = (uint)bVar33;
  *(undefined8 *)(lVar32 + 0x900) = uVar35;
  if (bVar33) {
    uVar30 = 0;
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  if ((int)uVar31 < 0) {
    uVar31 = uVar31 & 0x7fffffff;
    Ordinal_9(&local_1e8);
  }
  if ((uVar31 >> 0x1e & 1) != 0) {
    uVar31 = uVar31 & 0xbfffffff;
    Ordinal_9(&local_400);
  }
  if ((uVar31 >> 0x1d & 1) != 0) {
    LOCK();
    pppppppuVar25 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar25;
    *(int *)pppppppuVar25 = *(int *)pppppppuVar25 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
    }
  }
  FUN_140116a54(pppppppuVar21,*(undefined8 *)(lVar32 + 0x900));
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 == (undefined8 ******)0x0) {
    uVar35 = 0;
    pCVar13 = local_3c8;
  }
  else {
    uVar35 = FUN_1402d2e00(ppppppuVar19,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_3d8,0x1d9);
    pCVar13 = local_3c8;
    uVar35 = *puVar14;
    lStack_3f8 = *(longlong *)(*(longlong *)(local_3c8 + 0x7e60) + 0x150);
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,5);
    uVar36 = COleVariant(&local_1e8,&local_400);
    uVar36 = FUN_1400c0ae0(uVar36,&local_410,0x1c1);
    uVar30 = uVar30 | 0x1e;
    uVar35 = FUN_140116070(ppppppuVar19,uVar36,&local_1e8,uVar35);
    pppppppuVar21 = local_2c8;
  }
  *(undefined8 *)(lVar32 + 0x908) = uVar35;
  if ((uVar30 & 0x10) != 0) {
    uVar30 = uVar30 & 0xffffffef;
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  if ((uVar30 & 8) != 0) {
    uVar30 = uVar30 & 0xfffffff7;
    Ordinal_9(&local_1e8);
  }
  if ((uVar30 & 4) != 0) {
    uVar30 = uVar30 & 0xfffffffb;
    Ordinal_9(&local_400);
  }
  if ((uVar30 & 2) != 0) {
    uVar30 = uVar30 & 0xfffffffd;
    LOCK();
    pppppppuVar25 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar25;
    *(int *)pppppppuVar25 = *(int *)pppppppuVar25 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
    }
  }
  FUN_140116a54(pppppppuVar21,*(undefined8 *)(lVar32 + 0x908));
  pppppppuVar25 = local_338;
  FUN_140116a54(local_338,pppppppuVar21);
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 == (undefined8 ******)0x0) {
    uVar35 = 0;
  }
  else {
    FUN_1402d2e00(ppppppuVar19,0,0x160);
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,0xb);
    lStack_3f8 = CONCAT62(lStack_3f8._2_6_,
                          -(ushort)(*(char *)(*(longlong *)(pCVar13 + 0x7e60) + 0x23c) != '\0'));
    uVar35 = COleVariant(&local_1e8,&local_400);
    uVar35 = FUN_1400c0ae0(uVar35,&local_410,0x201);
    uVar30 = uVar30 | 0xe0;
    uVar35 = FUN_140116070(ppppppuVar19,uVar35,&local_1e8,&DAT_14034796c);
  }
  *(undefined8 *)(lVar32 + 0x910) = uVar35;
  if ((char)uVar30 < '\0') {
    uVar30 = uVar30 & 0xffffff7f;
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  if ((uVar30 & 0x40) != 0) {
    uVar30 = uVar30 & 0xffffffbf;
    Ordinal_9(&local_1e8);
  }
  if ((uVar30 & 0x20) != 0) {
    uVar30 = uVar30 & 0xffffffdf;
    Ordinal_9(&local_400);
  }
  FUN_140116a54(pppppppuVar25,*(undefined8 *)(lVar32 + 0x910));
  FUN_140116998(lVar32 + 0x1b0,pppppppuVar25,1);
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 == (undefined8 ******)0x0) {
    uVar35 = 0;
  }
  else {
    uVar35 = FUN_1402d2e00(ppppppuVar19,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_3d8,0x1db);
    uVar35 = *puVar14;
    puVar14 = (undefined8 *)(*(longlong *)(local_3c8 + 0x7e60) + 0x158);
    if (7 < *(ulonglong *)(*(longlong *)(local_3c8 + 0x7e60) + 0x170)) {
      puVar14 = (undefined8 *)*puVar14;
    }
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,8);
    lStack_3f8 = Ordinal_2(puVar14);
    if ((lStack_3f8 == 0) && (puVar14 != (undefined8 *)0x0)) {
                    /* WARNING: Subroutine does not return */
      FUN_14029d830(0x8007000e);
    }
    uVar36 = COleVariant(&local_1e8,&local_400);
    uVar36 = FUN_1400c0ae0(uVar36,&local_410,0x1c2);
    uVar30 = uVar30 | 0xf00;
    uVar35 = FUN_140116070(ppppppuVar19,uVar36,&local_1e8,uVar35);
  }
  *(undefined8 *)(lVar32 + 0x918) = uVar35;
  if (uVar30 >> 0xb != 0) {
    uVar30 = uVar30 & 0xfffff7ff;
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  if ((uVar30 >> 10 & 1) != 0) {
    uVar30 = uVar30 & 0xfffffbff;
    Ordinal_9(&local_1e8);
  }
  if ((uVar30 >> 9 & 1) != 0) {
    uVar30 = uVar30 & 0xfffffdff;
    Ordinal_9(&local_400);
  }
  uVar18 = local_390;
  puVar14 = local_1c8;
  puVar7 = puStack_1c0;
  if ((uVar30 >> 8 & 1) != 0) {
    uVar30 = uVar30 & 0xfffffeff;
    LOCK();
    pppppppuVar21 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar21;
    *(int *)pppppppuVar21 = *(int *)pppppppuVar21 + -1;
    UNLOCK();
    puVar14 = local_1c8;
    puVar7 = puStack_1c0;
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
      uVar18 = local_390;
      puVar14 = local_1c8;
      puVar7 = puStack_1c0;
    }
  }
  for (; puVar8 = puStack_1c0, local_390 = uVar18, puVar14 != puStack_1c0; puVar14 = puVar14 + 4) {
    puVar26 = puVar14;
    if (7 < (ulonglong)puVar14[3]) {
      puVar26 = (undefined8 *)*puVar14;
    }
    puStack_1c0 = puVar7;
    FUN_140116934(*(undefined8 *)(lVar32 + 0x918),puVar26,1);
    uVar18 = local_390;
    puVar7 = puStack_1c0;
    puStack_1c0 = puVar8;
  }
  puStack_1c0 = puVar7;
  FUN_140116a54(uVar18,*(undefined8 *)(lVar32 + 0x918));
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  uVar35 = 0;
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 != (undefined8 ******)0x0) {
    uVar35 = FUN_1402d2e00(ppppppuVar19,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_3d8,0x1dc);
    uVar35 = *puVar14;
    puVar14 = (undefined8 *)(*(longlong *)(local_3c8 + 0x7e60) + 0x178);
    if (7 < *(ulonglong *)(*(longlong *)(local_3c8 + 0x7e60) + 400)) {
      puVar14 = (undefined8 *)*puVar14;
    }
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,8);
    lStack_3f8 = Ordinal_2(puVar14);
    if ((lStack_3f8 == 0) && (puVar14 != (undefined8 *)0x0)) {
                    /* WARNING: Subroutine does not return */
      FUN_14029d830(0x8007000e);
    }
    uVar36 = COleVariant(&local_1e8,&local_400);
    uVar36 = FUN_1400c0ae0(uVar36,&local_410,0x1c3);
    uVar30 = uVar30 | 0xf000;
    uVar35 = FUN_140116070(ppppppuVar19,uVar36,&local_1e8,uVar35);
    uVar18 = local_390;
  }
  *(undefined8 *)(lVar32 + 0x920) = uVar35;
  if (uVar30 >> 0xf != 0) {
    uVar30 = uVar30 & 0xffff7fff;
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  if ((uVar30 >> 0xe & 1) != 0) {
    uVar30 = uVar30 & 0xffffbfff;
    Ordinal_9(&local_1e8);
  }
  if ((uVar30 >> 0xd & 1) != 0) {
    uVar30 = uVar30 & 0xffffdfff;
    Ordinal_9(&local_400);
  }
  puVar14 = local_1c8;
  puVar7 = puStack_1c0;
  if ((uVar30 >> 0xc & 1) != 0) {
    uVar30 = uVar30 & 0xffffefff;
    LOCK();
    pppppppuVar21 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar21;
    *(int *)pppppppuVar21 = *(int *)pppppppuVar21 + -1;
    UNLOCK();
    puVar14 = local_1c8;
    puVar7 = puStack_1c0;
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
      puVar14 = local_1c8;
      puVar7 = puStack_1c0;
    }
  }
  for (; puVar8 = puStack_1c0, puVar14 != puStack_1c0; puVar14 = puVar14 + 4) {
    puVar26 = puVar14;
    if (7 < (ulonglong)puVar14[3]) {
      puVar26 = (undefined8 *)*puVar14;
    }
    puStack_1c0 = puVar7;
    FUN_140116934(*(undefined8 *)(lVar32 + 0x920),puVar26,1);
    puVar7 = puStack_1c0;
    puStack_1c0 = puVar8;
  }
  puStack_1c0 = puVar7;
  FUN_140116a54(uVar18,*(undefined8 *)(lVar32 + 0x920));
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 == (undefined8 ******)0x0) {
    uVar35 = 0;
  }
  else {
    uVar35 = FUN_1402d2e00(ppppppuVar19,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_3d8,0x207);
    uVar35 = *puVar14;
    puVar14 = (undefined8 *)(*(longlong *)(local_3c8 + 0x7e60) + 0x198);
    if (7 < *(ulonglong *)(*(longlong *)(local_3c8 + 0x7e60) + 0x1b0)) {
      puVar14 = (undefined8 *)*puVar14;
    }
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,8);
    lStack_3f8 = Ordinal_2(puVar14);
    if ((lStack_3f8 == 0) && (puVar14 != (undefined8 *)0x0)) {
                    /* WARNING: Subroutine does not return */
      FUN_14029d830(0x8007000e);
    }
    uVar36 = COleVariant(&local_1e8,&local_400);
    uVar36 = FUN_1400c0ae0(uVar36,&local_410,0x206);
    uVar30 = uVar30 | 0xf0000;
    uVar35 = FUN_140116070(ppppppuVar19,uVar36,&local_1e8,uVar35);
    uVar18 = local_390;
  }
  *(undefined8 *)(lVar32 + 0x930) = uVar35;
  if (uVar30 >> 0x13 != 0) {
    uVar30 = uVar30 & 0xfff7ffff;
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  if ((uVar30 >> 0x12 & 1) != 0) {
    uVar30 = uVar30 & 0xfffbffff;
    Ordinal_9(&local_1e8);
  }
  if ((uVar30 >> 0x11 & 1) != 0) {
    uVar30 = uVar30 & 0xfffdffff;
    Ordinal_9(&local_400);
  }
  if ((uVar30 >> 0x10 & 1) != 0) {
    uVar30 = uVar30 & 0xfffeffff;
    LOCK();
    pppppppuVar21 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar21;
    *(int *)pppppppuVar21 = *(int *)pppppppuVar21 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
    }
  }
  FUN_140116a54(uVar18,*(undefined8 *)(lVar32 + 0x930));
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 == (undefined8 ******)0x0) {
    uVar35 = 0;
  }
  else {
    uVar35 = FUN_1402d2e00(ppppppuVar19,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_3d8,0x205);
    uVar35 = *puVar14;
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,0xb);
    lStack_3f8 = CONCAT62(lStack_3f8._2_6_,
                          -(ushort)(*(char *)(*(longlong *)(local_3c8 + 0x7e60) + 0x1b8) != '\0'));
    uVar36 = COleVariant(&local_1e8,&local_400);
    uVar36 = FUN_1400c0ae0(uVar36,&local_410,0x204);
    uVar30 = uVar30 | 0xf00000;
    uVar35 = FUN_140116070(ppppppuVar19,uVar36,&local_1e8,uVar35);
  }
  *(undefined8 *)(lVar32 + 0x928) = uVar35;
  if (uVar30 >> 0x17 != 0) {
    uVar30 = uVar30 & 0xff7fffff;
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  if ((uVar30 >> 0x16 & 1) != 0) {
    uVar30 = uVar30 & 0xffbfffff;
    Ordinal_9(&local_1e8);
  }
  if ((uVar30 >> 0x15 & 1) != 0) {
    uVar30 = uVar30 & 0xffdfffff;
    Ordinal_9(&local_400);
  }
  if ((uVar30 >> 0x14 & 1) != 0) {
    uVar30 = uVar30 & 0xffefffff;
    LOCK();
    pppppppuVar21 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar21;
    *(int *)pppppppuVar21 = *(int *)pppppppuVar21 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
    }
  }
  FUN_140116a54(uVar18,*(undefined8 *)(lVar32 + 0x928));
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 == (undefined8 ******)0x0) {
    uVar35 = 0;
  }
  else {
    uVar35 = FUN_1402d2e00(ppppppuVar19,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_3d8,0x1dd);
    uVar35 = *puVar14;
    puVar14 = (undefined8 *)(*(longlong *)(local_3c8 + 0x7e60) + 0x1e8);
    if (7 < *(ulonglong *)(*(longlong *)(local_3c8 + 0x7e60) + 0x200)) {
      puVar14 = (undefined8 *)*puVar14;
    }
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,8);
    lStack_3f8 = Ordinal_2(puVar14);
    if ((lStack_3f8 == 0) && (puVar14 != (undefined8 *)0x0)) {
                    /* WARNING: Subroutine does not return */
      FUN_14029d830(0x8007000e);
    }
    uVar36 = COleVariant(&local_1e8,&local_400);
    uVar36 = FUN_1400c0ae0(uVar36,&local_410,0x1c4);
    uVar30 = uVar30 | 0xf000000;
    uVar35 = FUN_140116070(ppppppuVar19,uVar36,&local_1e8,uVar35);
    uVar18 = local_390;
  }
  *(undefined8 *)(lVar32 + 0x938) = uVar35;
  if (uVar30 >> 0x1b != 0) {
    uVar30 = uVar30 & 0xf7ffffff;
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  if ((uVar30 >> 0x1a & 1) != 0) {
    uVar30 = uVar30 & 0xfbffffff;
    Ordinal_9(&local_1e8);
  }
  if ((uVar30 >> 0x19 & 1) != 0) {
    uVar30 = uVar30 & 0xfdffffff;
    Ordinal_9(&local_400);
  }
  puVar14 = local_1c8;
  puVar7 = puStack_1c0;
  if ((uVar30 >> 0x18 & 1) != 0) {
    uVar30 = uVar30 & 0xfeffffff;
    LOCK();
    pppppppuVar21 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar21;
    *(int *)pppppppuVar21 = *(int *)pppppppuVar21 + -1;
    UNLOCK();
    puVar14 = local_1c8;
    puVar7 = puStack_1c0;
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
      puVar14 = local_1c8;
      puVar7 = puStack_1c0;
    }
  }
  for (; puVar8 = puStack_1c0, puVar14 != puStack_1c0; puVar14 = puVar14 + 4) {
    puVar26 = puVar14;
    if (7 < (ulonglong)puVar14[3]) {
      puVar26 = (undefined8 *)*puVar14;
    }
    puStack_1c0 = puVar7;
    FUN_140116934(*(undefined8 *)(lVar32 + 0x938),puVar26,1);
    puVar7 = puStack_1c0;
    puStack_1c0 = puVar8;
  }
  puStack_1c0 = puVar7;
  FUN_140116a54(uVar18,*(undefined8 *)(lVar32 + 0x938));
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 == (undefined8 ******)0x0) {
    uVar35 = 0;
  }
  else {
    uVar35 = FUN_1402d2e00(ppppppuVar19,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_3d8,0x209);
    uVar35 = *puVar14;
    puVar14 = (undefined8 *)(*(longlong *)(local_3c8 + 0x7e60) + 0x208);
    if (7 < *(ulonglong *)(*(longlong *)(local_3c8 + 0x7e60) + 0x220)) {
      puVar14 = (undefined8 *)*puVar14;
    }
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,8);
    lStack_3f8 = Ordinal_2(puVar14);
    if ((lStack_3f8 == 0) && (puVar14 != (undefined8 *)0x0)) {
                    /* WARNING: Subroutine does not return */
      FUN_14029d830(0x8007000e);
    }
    uVar36 = COleVariant(&local_1e8,&local_400);
    uVar36 = FUN_1400c0ae0(uVar36,&local_410,0x208);
    uVar30 = uVar30 | 0xf0000000;
    uVar35 = FUN_140116070(ppppppuVar19,uVar36,&local_1e8,uVar35);
    uVar18 = local_390;
  }
  *(undefined8 *)(lVar32 + 0x940) = uVar35;
  if ((int)uVar30 < 0) {
    uVar30 = uVar30 & 0x7fffffff;
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  if ((uVar30 >> 0x1e & 1) != 0) {
    uVar30 = uVar30 & 0xbfffffff;
    Ordinal_9(&local_1e8);
  }
  if ((uVar30 >> 0x1d & 1) != 0) {
    uVar30 = uVar30 & 0xdfffffff;
    Ordinal_9(&local_400);
  }
  if ((uVar30 >> 0x1c & 1) != 0) {
    LOCK();
    pppppppuVar21 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar21;
    *(int *)pppppppuVar21 = *(int *)pppppppuVar21 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
    }
  }
  FUN_140116a54(uVar18,*(undefined8 *)(lVar32 + 0x940));
  pCVar13 = local_3c8;
  iVar10 = *(int *)(*(longlong *)(local_3c8 + 0x7e60) + 0x1e0) + 1;
  if (iVar10 < 0) {
    iVar10 = 0;
  }
  else if (9 < iVar10) {
    iVar10 = 9;
  }
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  ppuVar29 = &PTR_u_Auto_1403f2640;
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 == (undefined8 ******)0x0) {
    uVar35 = 0;
  }
  else {
    uVar35 = FUN_1402d2e00(ppppppuVar19,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_3d8,0x1de);
    uVar35 = *puVar14;
    puVar2 = (&PTR_u_Auto_1403f2640)[iVar10];
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,8);
    lStack_3f8 = Ordinal_2(puVar2);
    if ((lStack_3f8 == 0) && (puVar2 != (undefined *)0x0)) {
                    /* WARNING: Subroutine does not return */
      FUN_14029d830(0x8007000e);
    }
    uVar36 = COleVariant(&local_1e8,&local_400);
    uVar36 = FUN_1400c0ae0(uVar36,&local_410,0x1c5);
    bVar34 = true;
    bVar6 = true;
    bVar5 = true;
    bVar4 = true;
    uVar35 = FUN_140116070(ppppppuVar19,uVar36,&local_1e8,uVar35);
    pCVar13 = local_3c8;
  }
  *(undefined8 *)(lVar32 + 0x948) = uVar35;
  if (bVar5) {
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  if (bVar6) {
    Ordinal_9(&local_1e8);
  }
  if (bVar34) {
    Ordinal_9(&local_400);
  }
  if (bVar4) {
    LOCK();
    pppppppuVar21 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar21;
    *(int *)pppppppuVar21 = *(int *)pppppppuVar21 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
    }
  }
  bVar6 = false;
  bVar5 = false;
  bVar4 = false;
  puVar2 = PTR_u_Auto_1403f2640;
  while (puVar2 != (undefined *)0x0) {
    FUN_140116934(*(undefined8 *)(lVar32 + 0x948),puVar2,1);
    ppuVar29 = ppuVar29 + 1;
    puVar2 = *ppuVar29;
  }
  *(undefined4 *)(*(longlong *)(lVar32 + 0x948) + 0x7c) = 0;
  FUN_140116a54(local_390,*(undefined8 *)(lVar32 + 0x948));
  FUN_140116998(lVar32 + 0x1b0,local_390,1);
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 == (undefined8 ******)0x0) {
    uVar35 = 0;
  }
  else {
    uVar35 = FUN_1402d2e00(ppppppuVar19,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_3d8,0x1df);
    uVar35 = *puVar14;
    puVar14 = (undefined8 *)(*(longlong *)(pCVar13 + 0x7e60) + 0x280);
    if (7 < *(ulonglong *)(*(longlong *)(pCVar13 + 0x7e60) + 0x298)) {
      puVar14 = (undefined8 *)*puVar14;
    }
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,8);
    lStack_3f8 = Ordinal_2(puVar14);
    if ((lStack_3f8 == 0) && (puVar14 != (undefined8 *)0x0)) {
                    /* WARNING: Subroutine does not return */
      FUN_14029d830(0x8007000e);
    }
    uVar36 = COleVariant(&local_1e8,&local_400);
    uVar36 = FUN_1400c0ae0(uVar36,&local_410,0x1c6);
    bVar6 = true;
    bVar5 = true;
    bVar4 = true;
    uVar35 = FUN_140116070(ppppppuVar19,uVar36,&local_1e8,uVar35);
  }
  *(undefined8 *)(lVar32 + 0x950) = uVar35;
  if (bVar4) {
    Ordinal_9(&local_1e8);
  }
  if (bVar5) {
    Ordinal_9(&local_400);
  }
  if (bVar6) {
    LOCK();
    pppppppuVar21 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar21;
    *(int *)pppppppuVar21 = *(int *)pppppppuVar21 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
    }
  }
  uVar35 = local_328;
  bVar34 = false;
  bVar6 = false;
  bVar5 = false;
  bVar4 = false;
  FUN_140116a54(local_328,*(undefined8 *)(lVar32 + 0x950));
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 == (undefined8 ******)0x0) {
    uVar36 = 0;
  }
  else {
    uVar35 = FUN_1402d2e00(ppppppuVar19,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_3d8,0x1e0);
    uVar35 = *puVar14;
    puVar14 = (undefined8 *)(*(longlong *)(pCVar13 + 0x7e60) + 0x2a0);
    if (7 < *(ulonglong *)(*(longlong *)(pCVar13 + 0x7e60) + 0x2b8)) {
      puVar14 = (undefined8 *)*puVar14;
    }
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,8);
    lStack_3f8 = Ordinal_2(puVar14);
    if ((lStack_3f8 == 0) && (puVar14 != (undefined8 *)0x0)) {
                    /* WARNING: Subroutine does not return */
      FUN_14029d830(0x8007000e);
    }
    uVar36 = COleVariant(&local_1e8,&local_400);
    uVar36 = FUN_1400c0ae0(uVar36,&local_410,0x1c7);
    bVar34 = true;
    bVar6 = true;
    bVar5 = true;
    bVar4 = true;
    uVar36 = FUN_140116070(ppppppuVar19,uVar36,&local_1e8,uVar35);
    uVar35 = local_328;
  }
  *(undefined8 *)(lVar32 + 0x958) = uVar36;
  if (bVar4) {
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  if (bVar5) {
    Ordinal_9(&local_1e8);
  }
  if (bVar6) {
    Ordinal_9(&local_400);
  }
  if (bVar34) {
    LOCK();
    pppppppuVar21 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar21;
    *(int *)pppppppuVar21 = *(int *)pppppppuVar21 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
    }
  }
  bVar34 = false;
  bVar6 = false;
  bVar5 = false;
  bVar4 = false;
  FUN_140116a54(uVar35,*(undefined8 *)(lVar32 + 0x958));
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 == (undefined8 ******)0x0) {
    uVar36 = 0;
  }
  else {
    uVar35 = FUN_1402d2e00(ppppppuVar19,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_3d8,0x1e1);
    uVar35 = *puVar14;
    puVar14 = (undefined8 *)(*(longlong *)(pCVar13 + 0x7e60) + 0x2c0);
    if (7 < *(ulonglong *)(*(longlong *)(pCVar13 + 0x7e60) + 0x2d8)) {
      puVar14 = (undefined8 *)*puVar14;
    }
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,8);
    lStack_3f8 = Ordinal_2(puVar14);
    if ((lStack_3f8 == 0) && (puVar14 != (undefined8 *)0x0)) {
                    /* WARNING: Subroutine does not return */
      FUN_14029d830(0x8007000e);
    }
    uVar36 = COleVariant(&local_1e8,&local_400);
    uVar36 = FUN_1400c0ae0(uVar36,&local_410,0x1c8);
    bVar34 = true;
    bVar6 = true;
    bVar5 = true;
    bVar4 = true;
    uVar36 = FUN_140116070(ppppppuVar19,uVar36,&local_1e8,uVar35);
    uVar35 = local_328;
  }
  *(undefined8 *)(lVar32 + 0x960) = uVar36;
  if (bVar4) {
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  if (bVar5) {
    Ordinal_9(&local_1e8);
  }
  if (bVar6) {
    Ordinal_9(&local_400);
  }
  if (bVar34) {
    LOCK();
    pppppppuVar21 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar21;
    *(int *)pppppppuVar21 = *(int *)pppppppuVar21 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
    }
  }
  bVar34 = false;
  bVar6 = false;
  bVar5 = false;
  bVar4 = false;
  FUN_140116a54(uVar35,*(undefined8 *)(lVar32 + 0x960));
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 == (undefined8 ******)0x0) {
    uVar36 = 0;
  }
  else {
    uVar35 = FUN_1402d2e00(ppppppuVar19,0,0x160);
    puVar14 = (undefined8 *)FUN_1400c0ae0(uVar35,&local_3d8,0x1e2);
    uVar35 = *puVar14;
    puVar14 = (undefined8 *)(*(longlong *)(pCVar13 + 0x7e60) + 0x2e0);
    if (7 < *(ulonglong *)(*(longlong *)(pCVar13 + 0x7e60) + 0x2f8)) {
      puVar14 = (undefined8 *)*puVar14;
    }
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,8);
    lStack_3f8 = Ordinal_2(puVar14);
    if ((lStack_3f8 == 0) && (puVar14 != (undefined8 *)0x0)) {
                    /* WARNING: Subroutine does not return */
      FUN_14029d830(0x8007000e);
    }
    uVar36 = COleVariant(&local_1e8,&local_400);
    uVar36 = FUN_1400c0ae0(uVar36,&local_410,0x1c9);
    bVar34 = true;
    bVar6 = true;
    bVar5 = true;
    bVar4 = true;
    uVar36 = FUN_140116070(ppppppuVar19,uVar36,&local_1e8,uVar35);
    uVar35 = local_328;
  }
  *(undefined8 *)(lVar32 + 0x968) = uVar36;
  if (bVar4) {
    LOCK();
    piVar1 = (int *)(local_410 + -8);
    iVar10 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (**(code **)(**(longlong **)(local_410 + -0x18) + 8))();
    }
  }
  if (bVar5) {
    Ordinal_9(&local_1e8);
  }
  if (bVar6) {
    Ordinal_9(&local_400);
  }
  if (bVar34) {
    LOCK();
    pppppppuVar21 = local_3d8 + -1;
    iVar10 = *(int *)pppppppuVar21;
    *(int *)pppppppuVar21 = *(int *)pppppppuVar21 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_3d8[-3])[1])();
    }
  }
  FUN_140116a54(uVar35,*(undefined8 *)(lVar32 + 0x968));
  FUN_140116998(lVar32 + 0x1b0,uVar35,1);
  lVar20 = (**(code **)(**(longlong **)(lVar32 + 0x898) + 0x160))();
  if (*(longlong *)(lVar20 + 8) == 0) {
    local_368 = (undefined8 *******)0x0;
    uStack_360 = 0;
    local_358 = 0;
    uStack_350 = 0;
    FUN_140003b50(&local_368,&DAT_14034796c,0);
    pppppppuVar21 = &local_368;
    bVar5 = true;
    bVar4 = false;
    puVar27 = &uStack_350;
  }
  else {
    local_388 = (undefined8 *******)0x0;
    uStack_380 = 0;
    local_378 = 0;
    local_370 = 0;
    lVar24 = -1;
    do {
      lVar24 = lVar24 + 1;
    } while (*(short *)(*(longlong *)(lVar20 + 8) + lVar24 * 2) != 0);
    FUN_140003b50(&local_388);
    pppppppuVar21 = &local_388;
    bVar5 = false;
    bVar4 = true;
    plVar23 = &local_378;
    puVar27 = &local_370;
  }
  pppppppuVar25 = (undefined8 *******)*pppppppuVar21;
  local_208 = pppppppuVar25;
  ppppppuStack_200 = pppppppuVar21[1];
  ppppppuVar19 = pppppppuVar21[2];
  ppppppuVar3 = pppppppuVar21[3];
  local_1f8 = ppppppuVar19;
  ppppppuStack_1f0 = ppppppuVar3;
  *plVar23 = 0;
  *puVar27 = 7;
  *(undefined2 *)pppppppuVar21 = 0;
  if (bVar4) {
    FUN_140002a40(&local_388);
  }
  if (bVar5) {
    FUN_140002a40(&local_368);
  }
  bVar6 = false;
  bVar5 = false;
  bVar4 = false;
  pppppppuVar21 = &local_208;
  if ((undefined8 ******)0x7 < ppppppuVar3) {
    pppppppuVar21 = pppppppuVar25;
  }
  if (ppppppuVar19 == (undefined8 ******)0xb) {
    pwVar22 = L"WORLD\'S END";
    lVar20 = 0xb;
    do {
      if (*(wchar_t *)((longlong)pwVar22 + (longlong)(pppppppuVar21 + -0x2806929a)) != *pwVar22) {
        iVar10 = 1;
        if ((ushort)*(wchar_t *)((longlong)pwVar22 + (longlong)(pppppppuVar21 + -0x2806929a)) <
            (ushort)*pwVar22) {
          iVar10 = -1;
        }
        goto LAB_14002891b;
      }
      pwVar22 = pwVar22 + 1;
      lVar20 = lVar20 + -1;
    } while (lVar20 != 0);
    iVar10 = 0;
LAB_14002891b:
    bVar34 = iVar10 == 0;
    bVar33 = iVar10 != 0;
  }
  else {
    bVar34 = false;
    bVar33 = true;
  }
  FUN_140002a40(&local_208);
  FUN_14011ef7c(*(undefined8 *)(lVar32 + 0x8a8),bVar34,1);
  FUN_14011ef7c(*(undefined8 *)(lVar32 + 0x8b0),bVar33,1);
  lVar20 = local_348[0];
  FUN_140116998(lVar32 + 0x1b0,local_348[0],1);
  ppppppuVar19 = (undefined8 ******)FUN_1400f3188(0x160);
  local_3b8 = (undefined8 *******)ppppppuVar19;
  if (ppppppuVar19 == (undefined8 ******)0x0) {
    uVar35 = 0;
  }
  else {
    FUN_1402d2e00(ppppppuVar19,0,0x160);
    local_400 = (undefined8 *******)CONCAT62(local_400._2_6_,0x16);
    lStack_3f8 = CONCAT44(lStack_3f8._4_4_,*(undefined4 *)(*(longlong *)(pCVar13 + 0x7e60) + 4));
    COleVariant(&local_1e8,&local_400);
    plVar23 = (longlong *)FUN_140101490();
    if (plVar23 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
      FUN_140005e10(0x80004005);
    }
    lVar24 = (**(code **)(*plVar23 + 0x18))(plVar23);
    local_338 = (undefined8 *******)(lVar24 + 0x18);
    FUN_140005a10(&local_338,L"EXVER",5);
    bVar6 = true;
    bVar5 = true;
    bVar4 = true;
    uVar35 = FUN_140116070(ppppppuVar19,&local_338,&local_1e8,&DAT_14034796c);
  }
  *(undefined8 *)(lVar32 + 0x970) = uVar35;
  if (bVar4) {
    LOCK();
    ppppppuVar19 = local_338 + -1;
    iVar10 = *(int *)ppppppuVar19;
    *(int *)ppppppuVar19 = *(int *)ppppppuVar19 + -1;
    UNLOCK();
    if (iVar10 < 2) {
      (*(code *)(*local_338[-3])[1])();
    }
  }
  if (bVar5) {
    Ordinal_9(&local_1e8);
  }
  if (bVar6) {
    Ordinal_9(&local_400);
  }
  FUN_140116a54(lVar20,*(undefined8 *)(lVar32 + 0x970));
  FUN_14011ef7c(*(undefined8 *)(lVar32 + 0x8d8),*(int *)(*(longlong *)(pCVar13 + 0x7e60) + 4) < 1,1)
  ;
  FUN_140023db0(lVar32);
  FUN_140023ea0(lVar32,1);
  local_178.left = 0;
  local_178.top = 0;
  local_178.right = 0;
  local_178.bottom = 0;
  GetClientRect(*(HWND *)(lVar32 + 0x1f0),&local_178);
  PostMessageW(*(HWND *)(lVar32 + 0x1f0),5,0,
               (ulonglong)(ushort)((short)local_178.right - (short)local_178.left) |
               (longlong)
               (int)((uint)(ushort)((short)local_178.bottom - (short)local_178.top) << 0x10));
  puVar7 = puStack_1a8;
  uVar35 = extraout_XMM0_Qa_00;
  puVar14 = local_1b0;
  if (local_1b0 != (undefined8 *)0x0) {
    for (; puVar14 != puVar7; puVar14 = puVar14 + 4) {
      uVar35 = FUN_140002a40(puVar14);
    }
    uVar18 = (longlong)local_1a0 - (longlong)local_1b0 & 0xffffffffffffffe0;
    puVar14 = local_1b0;
    if (0xfff < uVar18) {
      puVar14 = (undefined8 *)local_1b0[-1];
      if (0x1f < (ulonglong)((longlong)local_1b0 + (-8 - (longlong)puVar14))) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(uVar35,uVar18 + 0x27);
      }
    }
    FUN_140004c40(puVar14);
    local_1b0 = (undefined8 *)0x0;
    puStack_1a8 = (undefined8 *)0x0;
    local_1a0 = (undefined8 *)0x0;
  }
  puVar7 = puStack_1c0;
  puVar14 = local_1c8;
  if (local_1c8 != (undefined8 *)0x0) {
    for (; puVar14 != puVar7; puVar14 = puVar14 + 4) {
      FUN_140002a40(puVar14);
    }
    puVar14 = local_1c8;
    if ((0xfff < ((longlong)local_1b8 - (longlong)local_1c8 & 0xffffffffffffffe0U)) &&
       (puVar14 = (undefined8 *)local_1c8[-1],
       0x1f < (ulonglong)((longlong)local_1c8 + (-8 - (longlong)puVar14)))) {
                    /* WARNING: Subroutine does not return */
      FUN_1402a2d34();
    }
    FUN_140004c40(puVar14);
  }
  return 1;
}


