=== FUN_14006de30 14006de30

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_14006de30(longlong param_1,undefined8 *param_2)

{
  char cVar1;
  longlong lVar2;
  undefined8 uVar3;
  undefined1 auStack_2b8 [32];
  undefined1 *local_298;
  undefined1 local_288 [32];
  undefined1 local_268 [48];
  longlong local_238;
  undefined8 local_230;
  undefined8 local_228;
  longlong local_220;
  undefined8 local_218;
  undefined8 local_210;
  longlong local_208;
  undefined8 local_200;
  undefined8 local_1f8;
  longlong local_1f0;
  undefined8 local_1e8;
  undefined8 local_1e0;
  longlong local_1d8;
  undefined8 local_1d0;
  undefined8 local_1c8;
  longlong local_1c0;
  undefined8 local_1b8;
  undefined8 local_1b0;
  longlong local_1a8;
  undefined8 local_1a0;
  undefined8 local_198;
  undefined1 local_170;
  longlong local_168;
  longlong lStack_160;
  undefined8 local_158;
  undefined8 uStack_150;
  undefined8 local_148;
  undefined1 local_140;
  undefined8 local_138;
  undefined8 uStack_130;
  undefined1 local_128;
  longlong local_118;
  undefined8 local_110;
  undefined8 local_108;
  longlong local_100;
  undefined8 local_f8;
  undefined8 local_f0;
  undefined1 local_e8 [208];
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_2b8;
  FUN_14006e320(local_e8,L"^#([a-zA-Z0-9]+)[ :]\\s*([\\s\\S]*)$");
  FUN_1402d2e00(local_268,0,0x180);
  local_238 = 0;
  local_230 = 0;
  local_228 = 0;
  local_220 = 0;
  local_218 = 0;
  local_210 = 0;
  local_208 = 0;
  local_200 = 0;
  local_1f8 = 0;
  local_1f0 = 0;
  local_1e8 = 0;
  local_1e0 = 0;
  local_1d8 = 0;
  local_1d0 = 0;
  local_1c8 = 0;
  local_1c0 = 0;
  local_1b8 = 0;
  local_1b0 = 0;
  local_1a8 = 0;
  local_1a0 = 0;
  local_198 = 0;
  local_170 = 0;
  local_168 = 0;
  lStack_160 = 0;
  local_158 = 0;
  uStack_150 = 0;
  local_148 = 0;
  local_140 = 0;
  local_138 = 0;
  uStack_130 = 0;
  local_128 = 0;
  local_118 = 0;
  local_110 = 0;
  local_108 = 0;
  local_100 = 0;
  local_f8 = 0;
  local_f0 = 0;
  if (7 < (ulonglong)param_2[3]) {
    param_2 = (undefined8 *)*param_2;
  }
  lVar2 = -1;
  do {
    lVar2 = lVar2 + 1;
  } while (*(short *)((longlong)param_2 + lVar2 * 2) != 0);
  local_298 = local_268;
  cVar1 = FUN_140075190(local_e8,param_2,(longlong)param_2 + lVar2 * 2,param_2);
  if ((cVar1 == '\0') || (0x17 < (lStack_160 - local_168) - 0x48U)) {
    uVar3 = 0;
  }
  else {
    uVar3 = FUN_14006e230(local_168 + 0x18,local_288);
    FUN_140003010(param_1,uVar3);
    FUN_140002a40(local_288);
    uVar3 = FUN_14006e230(local_168 + 0x30,local_288);
    FUN_140003010(param_1 + 0x20,uVar3);
    FUN_140002a40(local_288);
    uVar3 = 1;
  }
  if (local_100 != 0) {
    FUN_1402ad344();
  }
  if (local_118 != 0) {
    FUN_1402ad344();
  }
  FUN_140031e40(&local_168);
  if (local_1a8 != 0) {
    FUN_1402ad344();
  }
  if (local_1c0 != 0) {
    FUN_1402ad344();
  }
  if (local_1d8 != 0) {
    FUN_1402ad344();
  }
  if (local_1f0 != 0) {
    FUN_1402ad344();
  }
  if (local_208 != 0) {
    FUN_1402ad344();
  }
  if (local_220 != 0) {
    FUN_1402ad344();
  }
  if (local_238 != 0) {
    FUN_1402ad344();
  }
  FUN_14006e560(local_e8);
  return uVar3;
}


=== FUN_14006a330 14006a330

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_14006a330(longlong param_1,undefined8 *param_2)

{
  ushort *puVar1;
  ushort uVar2;
  undefined8 uVar3;
  undefined4 *puVar4;
  undefined8 *puVar5;
  undefined1 uVar6;
  char cVar7;
  short sVar8;
  int iVar9;
  undefined4 uVar10;
  wchar_t *pwVar11;
  short *******pppppppsVar12;
  ushort *puVar13;
  undefined8 *puVar14;
  undefined8 *puVar15;
  short *psVar16;
  undefined8 *puVar17;
  longlong *plVar18;
  short *******pppppppsVar19;
  longlong *plVar20;
  short sVar21;
  longlong lVar22;
  ushort *******pppppppuVar23;
  undefined8 *******pppppppuVar24;
  short *psVar25;
  short *psVar26;
  ulonglong uVar27;
  ulonglong uVar28;
  ulonglong uVar29;
  ulonglong uVar30;
  short *psVar31;
  longlong lVar32;
  undefined8 uVar33;
  undefined1 auStack_3b8 [32];
  undefined1 *local_398;
  ushort *******local_388;
  undefined8 uStack_380;
  undefined8 local_378;
  ulonglong local_370;
  ushort *******local_368;
  undefined8 uStack_360;
  undefined8 local_358;
  ulonglong local_350;
  undefined1 local_348 [32];
  undefined8 local_328;
  undefined8 uStack_320;
  undefined8 local_318;
  undefined8 local_310;
  undefined8 local_308;
  ulonglong uStack_300;
  undefined8 local_2f8;
  undefined8 local_2f0;
  short *******local_2e8;
  undefined8 uStack_2e0;
  longlong local_2d8;
  ulonglong local_2d0;
  undefined8 *******local_2c8;
  undefined8 uStack_2c0;
  undefined8 local_2b8;
  ulonglong local_2b0;
  undefined1 local_2a8 [48];
  longlong local_278;
  undefined8 local_270;
  undefined8 local_268;
  longlong local_260;
  undefined8 local_258;
  undefined8 local_250;
  longlong local_248;
  undefined8 local_240;
  undefined8 local_238;
  longlong local_230;
  undefined8 local_228;
  undefined8 local_220;
  longlong local_218;
  undefined8 local_210;
  undefined8 local_208;
  longlong local_200;
  undefined8 local_1f8;
  undefined8 local_1f0;
  longlong local_1e8;
  undefined8 local_1e0;
  undefined8 local_1d8;
  undefined1 local_1b0;
  longlong local_1a8;
  longlong lStack_1a0;
  undefined8 local_198;
  undefined8 uStack_190;
  undefined8 local_188;
  undefined1 local_180;
  undefined8 local_178;
  undefined8 uStack_170;
  undefined1 local_168;
  longlong local_158;
  undefined8 local_150;
  undefined8 local_148;
  longlong local_140;
  undefined8 local_138;
  undefined8 local_130;
  undefined1 local_128 [208];
  ulonglong local_58;
  
  local_58 = DAT_1403f19c0 ^ (ulonglong)auStack_3b8;
  uVar10 = 0;
  local_308 = (undefined8 *)((ulonglong)local_308 & 0xffffffff00000000);
  puVar17 = param_2;
  if (7 < (ulonglong)param_2[3]) {
    puVar17 = (undefined8 *)*param_2;
  }
  lVar32 = 1;
  if (param_2[2] == 5) {
    pwVar11 = L"TITLE";
    lVar22 = 5;
    do {
      if (*(wchar_t *)((longlong)(puVar17 + -0x2806a298) + (longlong)pwVar11) != *pwVar11) {
        iVar9 = 1;
        if ((ushort)*(wchar_t *)((longlong)(puVar17 + -0x2806a298) + (longlong)pwVar11) <
            (ushort)*pwVar11) {
          iVar9 = -1;
        }
        goto LAB_14006a3c3;
      }
      pwVar11 = pwVar11 + 1;
      lVar22 = lVar22 + -1;
    } while (lVar22 != 0);
    iVar9 = 0;
LAB_14006a3c3:
    if (iVar9 == 0) {
      psVar25 = (short *)(param_2 + 4);
      psVar16 = &DAT_140351d00;
      psVar26 = &DAT_140351d00;
      if (param_2[6] == 0) {
        FUN_1400034a0(&local_328,psVar25);
LAB_14006a49e:
        FUN_140003010(*(longlong *)(param_1 + 0x28) + 0x10,&local_328);
        FUN_140002a40(&local_328);
        return 1;
      }
      uVar30 = param_2[7];
      psVar31 = psVar25;
      if (7 < uVar30) {
        psVar31 = *(short **)psVar25;
      }
      sVar21 = 0x22;
      sVar8 = 0x22;
      do {
        if (*psVar31 == sVar8) {
          uVar29 = 1;
          goto LAB_14006a42b;
        }
        psVar26 = psVar26 + 1;
        sVar8 = *psVar26;
      } while (sVar8 != 0);
      uVar29 = 0;
LAB_14006a42b:
      psVar26 = psVar25;
      if (7 < uVar30) {
        psVar26 = *(short **)psVar25;
      }
      do {
        if (psVar26[param_2[6] + -1] == sVar21) goto LAB_14006a459;
        psVar16 = psVar16 + 1;
        sVar21 = *psVar16;
      } while (sVar21 != 0);
      lVar32 = 0;
LAB_14006a459:
      uVar28 = param_2[6];
      uVar27 = (uVar28 - lVar32) - uVar29;
      local_328 = (undefined8 *)0x0;
      uStack_320 = 0;
      local_318 = 0;
      local_310 = 0;
      if (uVar29 <= uVar28) {
        if (uVar28 - uVar29 < uVar27) {
          uVar27 = uVar28 - uVar29;
        }
        if (7 < uVar30) {
          psVar25 = *(short **)psVar25;
        }
        FUN_140003b50(&local_328,psVar25 + uVar29,uVar27);
        goto LAB_14006a49e;
      }
      goto LAB_14006be1b;
    }
  }
  puVar17 = param_2;
  if (7 < (ulonglong)param_2[3]) {
    puVar17 = (undefined8 *)*param_2;
  }
  if (param_2[2] == 6) {
    pwVar11 = L"ARTIST";
    lVar22 = 6;
    do {
      if (*(wchar_t *)((longlong)(puVar17 + -0x2806a29c) + (longlong)pwVar11) != *pwVar11) {
        iVar9 = 1;
        if ((ushort)*(wchar_t *)((longlong)(puVar17 + -0x2806a29c) + (longlong)pwVar11) <
            (ushort)*pwVar11) {
          iVar9 = -1;
        }
        goto LAB_14006a502;
      }
      pwVar11 = pwVar11 + 1;
      lVar22 = lVar22 + -1;
    } while (lVar22 != 0);
    iVar9 = 0;
LAB_14006a502:
    if (iVar9 == 0) {
      psVar25 = (short *)(param_2 + 4);
      psVar16 = &DAT_140351d00;
      psVar26 = &DAT_140351d00;
      if (param_2[6] == 0) {
        FUN_1400034a0(&local_328,psVar25);
LAB_14006a5de:
        FUN_140003010(*(longlong *)(param_1 + 0x28) + 0x50,&local_328);
        FUN_140002a40(&local_328);
        return 1;
      }
      psVar31 = psVar25;
      if (7 < (ulonglong)param_2[7]) {
        psVar31 = *(short **)psVar25;
      }
      sVar21 = 0x22;
      sVar8 = 0x22;
      do {
        if (*psVar31 == sVar8) {
          uVar30 = 1;
          goto LAB_14006a563;
        }
        psVar26 = psVar26 + 1;
        sVar8 = *psVar26;
      } while (sVar8 != 0);
      uVar30 = 0;
LAB_14006a563:
      psVar26 = psVar25;
      if (7 < (ulonglong)param_2[7]) {
        psVar26 = *(short **)psVar25;
      }
      do {
        if (psVar26[param_2[6] + -1] == sVar21) goto LAB_14006a598;
        psVar16 = psVar16 + 1;
        sVar21 = *psVar16;
      } while (sVar21 != 0);
      lVar32 = 0;
LAB_14006a598:
      uVar29 = param_2[6];
      uVar28 = (uVar29 - lVar32) - uVar30;
      local_328 = (undefined8 *)0x0;
      uStack_320 = 0;
      local_318 = 0;
      local_310 = 0;
      if (uVar30 <= uVar29) {
        if (uVar29 - uVar30 < uVar28) {
          uVar28 = uVar29 - uVar30;
        }
        if (7 < (ulonglong)param_2[7]) {
          psVar25 = *(short **)psVar25;
        }
        FUN_140003b50(&local_328,psVar25 + uVar30,uVar28);
        goto LAB_14006a5de;
      }
      goto LAB_14006be1b;
    }
  }
  puVar17 = param_2;
  if (7 < (ulonglong)param_2[3]) {
    puVar17 = (undefined8 *)*param_2;
  }
  if (param_2[2] == 8) {
    pwVar11 = L"DESIGNER";
    lVar22 = 8;
    do {
      if (*(wchar_t *)((longlong)(puVar17 + -0x2806a2a0) + (longlong)pwVar11) != *pwVar11) {
        iVar9 = 1;
        if ((ushort)*(wchar_t *)((longlong)(puVar17 + -0x2806a2a0) + (longlong)pwVar11) <
            (ushort)*pwVar11) {
          iVar9 = -1;
        }
        goto LAB_14006a642;
      }
      pwVar11 = pwVar11 + 1;
      lVar22 = lVar22 + -1;
    } while (lVar22 != 0);
    iVar9 = 0;
LAB_14006a642:
    if (iVar9 == 0) {
      psVar25 = (short *)(param_2 + 4);
      psVar16 = &DAT_140351d00;
      psVar26 = &DAT_140351d00;
      if (param_2[6] == 0) {
        FUN_1400034a0(&local_328,psVar25);
LAB_14006a71e:
        FUN_140003010(*(longlong *)(param_1 + 0x28) + 0x90,&local_328);
        FUN_140002a40(&local_328);
        return 1;
      }
      psVar31 = psVar25;
      if (7 < (ulonglong)param_2[7]) {
        psVar31 = *(short **)psVar25;
      }
      sVar21 = 0x22;
      sVar8 = 0x22;
      do {
        if (*psVar31 == sVar8) {
          uVar30 = 1;
          goto LAB_14006a6a3;
        }
        psVar26 = psVar26 + 1;
        sVar8 = *psVar26;
      } while (sVar8 != 0);
      uVar30 = 0;
LAB_14006a6a3:
      psVar26 = psVar25;
      if (7 < (ulonglong)param_2[7]) {
        psVar26 = *(short **)psVar25;
      }
      do {
        if (psVar26[param_2[6] + -1] == sVar21) goto LAB_14006a6d8;
        psVar16 = psVar16 + 1;
        sVar21 = *psVar16;
      } while (sVar21 != 0);
      lVar32 = 0;
LAB_14006a6d8:
      uVar29 = param_2[6];
      uVar28 = (uVar29 - lVar32) - uVar30;
      local_328 = (undefined8 *)0x0;
      uStack_320 = 0;
      local_318 = 0;
      local_310 = 0;
      if (uVar30 <= uVar29) {
        if (uVar29 - uVar30 < uVar28) {
          uVar28 = uVar29 - uVar30;
        }
        if (7 < (ulonglong)param_2[7]) {
          psVar25 = *(short **)psVar25;
        }
        FUN_140003b50(&local_328,psVar25 + uVar30,uVar28);
        goto LAB_14006a71e;
      }
      goto LAB_14006be1b;
    }
  }
  puVar17 = param_2;
  if (7 < (ulonglong)param_2[3]) {
    puVar17 = (undefined8 *)*param_2;
  }
  if (param_2[2] == 9) {
    pwVar11 = L"PLAYLEVEL";
    lVar22 = 9;
    do {
      if (*(wchar_t *)((longlong)pwVar11 + (longlong)(puVar17 + -0x2806a2a6)) != *pwVar11) {
        iVar9 = 1;
        if ((ushort)*(wchar_t *)((longlong)pwVar11 + (longlong)(puVar17 + -0x2806a2a6)) <
            (ushort)*pwVar11) {
          iVar9 = -1;
        }
        goto LAB_14006a78e;
      }
      pwVar11 = pwVar11 + 1;
      lVar22 = lVar22 + -1;
    } while (lVar22 != 0);
    iVar9 = 0;
LAB_14006a78e:
    if (iVar9 == 0) {
      psVar25 = (short *)(param_2 + 4);
      psVar16 = &DAT_140351d00;
      psVar26 = &DAT_140351d00;
      if (param_2[6] == 0) {
        FUN_1400034a0(&local_328,psVar25);
LAB_14006a864:
        FUN_140003010(*(longlong *)(param_1 + 0x28) + 0xb8,&local_328);
        FUN_140002a40(&local_328);
        return 1;
      }
      psVar31 = psVar25;
      if (7 < (ulonglong)param_2[7]) {
        psVar31 = *(short **)psVar25;
      }
      sVar21 = 0x22;
      sVar8 = 0x22;
      do {
        if (*psVar31 == sVar8) {
          uVar30 = 1;
          goto LAB_14006a7ef;
        }
        psVar26 = psVar26 + 1;
        sVar8 = *psVar26;
      } while (sVar8 != 0);
      uVar30 = 0;
LAB_14006a7ef:
      psVar26 = psVar25;
      if (7 < (ulonglong)param_2[7]) {
        psVar26 = *(short **)psVar25;
      }
      do {
        if (psVar26[param_2[6] + -1] == sVar21) goto LAB_14006a81e;
        psVar16 = psVar16 + 1;
        sVar21 = *psVar16;
      } while (sVar21 != 0);
      lVar32 = 0;
LAB_14006a81e:
      uVar29 = param_2[6];
      uVar28 = (uVar29 - lVar32) - uVar30;
      local_328 = (undefined8 *)0x0;
      uStack_320 = 0;
      local_318 = 0;
      local_310 = 0;
      if (uVar30 <= uVar29) {
        if (uVar29 - uVar30 < uVar28) {
          uVar28 = uVar29 - uVar30;
        }
        if (7 < (ulonglong)param_2[7]) {
          psVar25 = *(short **)psVar25;
        }
        FUN_140003b50(&local_328,psVar25 + uVar30,uVar28);
        goto LAB_14006a864;
      }
      goto LAB_14006be1b;
    }
  }
  puVar17 = param_2;
  if (7 < (ulonglong)param_2[3]) {
    puVar17 = (undefined8 *)*param_2;
  }
  if (param_2[2] == 10) {
    pwVar11 = L"DIFFICULTY";
    lVar22 = 10;
    do {
      if (*(wchar_t *)((longlong)pwVar11 + (longlong)(puVar17 + -0x2806a2a3)) != *pwVar11) {
        iVar9 = 1;
        if ((ushort)*(wchar_t *)((longlong)pwVar11 + (longlong)(puVar17 + -0x2806a2a3)) <
            (ushort)*pwVar11) {
          iVar9 = -1;
        }
        goto LAB_14006a8ce;
      }
      pwVar11 = pwVar11 + 1;
      lVar22 = lVar22 + -1;
    } while (lVar22 != 0);
    iVar9 = 0;
LAB_14006a8ce:
    if (iVar9 == 0) {
      psVar25 = (short *)(param_2 + 4);
      psVar16 = &DAT_140351d00;
      psVar26 = &DAT_140351d00;
      if (param_2[6] == 0) {
        FUN_1400034a0(&local_2e8,psVar25);
      }
      else {
        psVar31 = psVar25;
        if (7 < (ulonglong)param_2[7]) {
          psVar31 = *(short **)psVar25;
        }
        sVar21 = 0x22;
        sVar8 = 0x22;
        do {
          if (*psVar31 == sVar8) {
            uVar30 = 1;
            goto LAB_14006a92f;
          }
          psVar26 = psVar26 + 1;
          sVar8 = *psVar26;
        } while (sVar8 != 0);
        uVar30 = 0;
LAB_14006a92f:
        psVar26 = psVar25;
        if (7 < (ulonglong)param_2[7]) {
          psVar26 = *(short **)psVar25;
        }
        do {
          if (psVar26[param_2[6] + -1] == sVar21) goto LAB_14006a95e;
          psVar16 = psVar16 + 1;
          sVar21 = *psVar16;
        } while (sVar21 != 0);
        lVar32 = 0;
LAB_14006a95e:
        uVar29 = param_2[6];
        uVar28 = (uVar29 - lVar32) - uVar30;
        local_2e8 = (short *******)0x0;
        uStack_2e0 = 0;
        local_2d8 = 0;
        local_2d0 = 0;
        if (uVar29 < uVar30) {
                    /* WARNING: Subroutine does not return */
          FUN_140008620();
        }
        if (uVar29 - uVar30 < uVar28) {
          uVar28 = uVar29 - uVar30;
        }
        if (7 < (ulonglong)param_2[7]) {
          psVar25 = *(short **)psVar25;
        }
        FUN_140003b50(&local_2e8,psVar25 + uVar30,uVar28);
      }
      pppppppsVar19 = (short *******)&local_2e8;
      if (7 < local_2d0) {
        pppppppsVar19 = local_2e8;
      }
      if (local_2d8 != 0) {
        pppppppsVar12 = pppppppsVar19;
        lVar32 = local_2d8;
        do {
          if (*(short *)pppppppsVar12 == 0x3a) {
            if ((pppppppsVar12 != (short *******)0x0) &&
               ((longlong)pppppppsVar12 - (longlong)pppppppsVar19 >> 1 != -1)) {
              *(undefined4 *)(*(longlong *)(param_1 + 0x28) + 0xb0) = 4;
              local_308 = (undefined8 *)0x0;
              uStack_300 = 0;
              local_2f8 = 0;
              lVar32 = FUN_140060010(&local_308,&local_2e8,0x3a,2);
              if (lVar32 == 2) {
                puVar17 = (undefined8 *)(*(longlong *)(param_1 + 0x28) + 0xb8);
                if (puVar17 != local_308) {
                  puVar15 = local_308;
                  if (7 < (ulonglong)local_308[3]) {
                    puVar15 = (undefined8 *)*local_308;
                  }
                  FUN_14000cf80(puVar17,puVar15,local_308[2]);
                }
                plVar20 = local_308 + 4;
                plVar18 = (longlong *)(*(longlong *)(param_1 + 0x28) + 0xd8);
                if (plVar18 != plVar20) {
                  if (7 < (ulonglong)local_308[7]) {
                    plVar20 = (longlong *)*plVar20;
                  }
                  FUN_14000cf80(plVar18,plVar20,local_308[6]);
                }
              }
              FUN_14002b460(&local_308);
              goto LAB_14006aaf5;
            }
            break;
          }
          pppppppsVar12 = (short *******)((longlong)pppppppsVar12 + 2);
          lVar32 = lVar32 + -1;
        } while (lVar32 != 0);
      }
      pppppppsVar19 = (short *******)&local_2e8;
      if (7 < local_2d0) {
        pppppppsVar19 = local_2e8;
      }
      iVar9 = FUN_1402a8c84(pppppppsVar19);
      if (0 < iVar9) {
        pppppppsVar19 = (short *******)&local_2e8;
        if (7 < local_2d0) {
          pppppppsVar19 = local_2e8;
        }
        iVar9 = FUN_1402a8c84(pppppppsVar19);
        if (4 < iVar9) {
          uVar10 = 5;
          goto LAB_14006aaeb;
        }
      }
      pppppppsVar19 = (short *******)&local_2e8;
      if (7 < local_2d0) {
        pppppppsVar19 = local_2e8;
      }
      iVar9 = FUN_1402a8c84(pppppppsVar19);
      if (0 < iVar9) {
        pppppppsVar19 = (short *******)&local_2e8;
        if (7 < local_2d0) {
          pppppppsVar19 = local_2e8;
        }
        uVar10 = FUN_1402a8c84(pppppppsVar19);
      }
LAB_14006aaeb:
      *(undefined4 *)(*(longlong *)(param_1 + 0x28) + 0xb0) = uVar10;
LAB_14006aaf5:
      FUN_140002a40(&local_2e8);
      return 1;
    }
  }
  puVar17 = param_2;
  if (7 < (ulonglong)param_2[3]) {
    puVar17 = (undefined8 *)*param_2;
  }
  if (param_2[2] == 6) {
    pwVar11 = L"SONGID";
    lVar22 = 6;
    do {
      if (*(wchar_t *)((longlong)(puVar17 + -0x2806a2af) + (longlong)pwVar11) != *pwVar11) {
        iVar9 = 1;
        if ((ushort)*(wchar_t *)((longlong)(puVar17 + -0x2806a2af) + (longlong)pwVar11) <
            (ushort)*pwVar11) {
          iVar9 = -1;
        }
        goto LAB_14006ab4e;
      }
      pwVar11 = pwVar11 + 1;
      lVar22 = lVar22 + -1;
    } while (lVar22 != 0);
    iVar9 = 0;
LAB_14006ab4e:
    if (iVar9 == 0) {
      psVar25 = (short *)(param_2 + 4);
      psVar16 = &DAT_140351d00;
      psVar26 = &DAT_140351d00;
      if (param_2[6] == 0) {
        FUN_1400034a0(&local_328,psVar25);
LAB_14006ac24:
        FUN_140003010(*(longlong *)(param_1 + 0x28) + 0x100,&local_328);
        FUN_140002a40(&local_328);
        return 1;
      }
      psVar31 = psVar25;
      if (7 < (ulonglong)param_2[7]) {
        psVar31 = *(short **)psVar25;
      }
      sVar21 = 0x22;
      sVar8 = 0x22;
      do {
        if (*psVar31 == sVar8) {
          uVar30 = 1;
          goto LAB_14006abaf;
        }
        psVar26 = psVar26 + 1;
        sVar8 = *psVar26;
      } while (sVar8 != 0);
      uVar30 = 0;
LAB_14006abaf:
      psVar26 = psVar25;
      if (7 < (ulonglong)param_2[7]) {
        psVar26 = *(short **)psVar25;
      }
      do {
        if (psVar26[param_2[6] + -1] == sVar21) goto LAB_14006abde;
        psVar16 = psVar16 + 1;
        sVar21 = *psVar16;
      } while (sVar21 != 0);
      lVar32 = 0;
LAB_14006abde:
      uVar29 = param_2[6];
      uVar28 = (uVar29 - lVar32) - uVar30;
      local_328 = (undefined8 *)0x0;
      uStack_320 = 0;
      local_318 = 0;
      local_310 = 0;
      if (uVar30 <= uVar29) {
        if (uVar29 - uVar30 < uVar28) {
          uVar28 = uVar29 - uVar30;
        }
        if (7 < (ulonglong)param_2[7]) {
          psVar25 = *(short **)psVar25;
        }
        FUN_140003b50(&local_328,psVar25 + uVar30,uVar28);
        goto LAB_14006ac24;
      }
      goto LAB_14006be1b;
    }
  }
  puVar17 = param_2;
  if (7 < (ulonglong)param_2[3]) {
    puVar17 = (undefined8 *)*param_2;
  }
  if (param_2[2] == 4) {
    puVar13 = &DAT_140351d08;
    lVar22 = 4;
    do {
      if (*(ushort *)((longlong)(puVar17 + -0x2806a3a1) + (longlong)puVar13) != *puVar13) {
        iVar9 = 1;
        if (*(ushort *)((longlong)(puVar17 + -0x2806a3a1) + (longlong)puVar13) < *puVar13) {
          iVar9 = -1;
        }
        goto LAB_14006ac8e;
      }
      puVar13 = puVar13 + 1;
      lVar22 = lVar22 + -1;
    } while (lVar22 != 0);
    iVar9 = 0;
LAB_14006ac8e:
    if (iVar9 == 0) {
      psVar25 = (short *)(param_2 + 4);
      psVar16 = &DAT_140351d00;
      psVar26 = &DAT_140351d00;
      if (param_2[6] == 0) {
        FUN_1400034a0(&local_328,psVar25);
LAB_14006ad64:
        FUN_140003010(*(longlong *)(param_1 + 0x28) + 0x120,&local_328);
        FUN_140002a40(&local_328);
        return 1;
      }
      psVar31 = psVar25;
      if (7 < (ulonglong)param_2[7]) {
        psVar31 = *(short **)psVar25;
      }
      sVar21 = 0x22;
      sVar8 = 0x22;
      do {
        if (*psVar31 == sVar8) {
          uVar30 = 1;
          goto LAB_14006acef;
        }
        psVar26 = psVar26 + 1;
        sVar8 = *psVar26;
      } while (sVar8 != 0);
      uVar30 = 0;
LAB_14006acef:
      psVar26 = psVar25;
      if (7 < (ulonglong)param_2[7]) {
        psVar26 = *(short **)psVar25;
      }
      do {
        if (psVar26[param_2[6] + -1] == sVar21) goto LAB_14006ad1e;
        psVar16 = psVar16 + 1;
        sVar21 = *psVar16;
      } while (sVar21 != 0);
      lVar32 = 0;
LAB_14006ad1e:
      uVar29 = param_2[6];
      uVar28 = (uVar29 - lVar32) - uVar30;
      local_328 = (undefined8 *)0x0;
      uStack_320 = 0;
      local_318 = 0;
      local_310 = 0;
      if (uVar30 <= uVar29) {
        if (uVar29 - uVar30 < uVar28) {
          uVar28 = uVar29 - uVar30;
        }
        if (7 < (ulonglong)param_2[7]) {
          psVar25 = *(short **)psVar25;
        }
        FUN_140003b50(&local_328,psVar25 + uVar30,uVar28);
        goto LAB_14006ad64;
      }
      goto LAB_14006be1b;
    }
  }
  puVar17 = param_2;
  if (7 < (ulonglong)param_2[3]) {
    puVar17 = (undefined8 *)*param_2;
  }
  if (param_2[2] == 10) {
    pwVar11 = L"WAVEOFFSET";
    lVar22 = 10;
    while (*(wchar_t *)((longlong)(puVar17 + -0x2806a3a3) + (longlong)pwVar11) == *pwVar11) {
      pwVar11 = pwVar11 + 1;
      lVar22 = lVar22 + -1;
      if (lVar22 == 0) {
        plVar20 = param_2 + 4;
        if (7 < (ulonglong)param_2[7]) {
          plVar20 = (longlong *)*plVar20;
        }
        uVar33 = FUN_1402ad1bc(plVar20);
        *(undefined8 *)(*(longlong *)(param_1 + 0x28) + 0x140) = uVar33;
        return 1;
      }
    }
  }
  puVar17 = param_2;
  if (7 < (ulonglong)param_2[3]) {
    puVar17 = (undefined8 *)*param_2;
  }
  if (param_2[2] == 6) {
    pwVar11 = L"JACKET";
    lVar22 = 6;
    do {
      if (*(wchar_t *)((longlong)(puVar17 + -0x2806a2b8) + (longlong)pwVar11) != *pwVar11) {
        iVar9 = 1;
        if ((ushort)*(wchar_t *)((longlong)(puVar17 + -0x2806a2b8) + (longlong)pwVar11) <
            (ushort)*pwVar11) {
          iVar9 = -1;
        }
        goto LAB_14006ae2e;
      }
      pwVar11 = pwVar11 + 1;
      lVar22 = lVar22 + -1;
    } while (lVar22 != 0);
    iVar9 = 0;
LAB_14006ae2e:
    if (iVar9 == 0) {
      psVar25 = (short *)(param_2 + 4);
      psVar16 = &DAT_140351d00;
      psVar26 = &DAT_140351d00;
      if (param_2[6] == 0) {
        FUN_1400034a0(&local_328,psVar25);
LAB_14006af04:
        FUN_140003010(*(longlong *)(param_1 + 0x28) + 0x158,&local_328);
        FUN_140002a40(&local_328);
        return 1;
      }
      psVar31 = psVar25;
      if (7 < (ulonglong)param_2[7]) {
        psVar31 = *(short **)psVar25;
      }
      sVar21 = 0x22;
      sVar8 = 0x22;
      do {
        if (*psVar31 == sVar8) {
          uVar30 = 1;
          goto LAB_14006ae8f;
        }
        psVar26 = psVar26 + 1;
        sVar8 = *psVar26;
      } while (sVar8 != 0);
      uVar30 = 0;
LAB_14006ae8f:
      psVar26 = psVar25;
      if (7 < (ulonglong)param_2[7]) {
        psVar26 = *(short **)psVar25;
      }
      do {
        if (psVar26[param_2[6] + -1] == sVar21) goto LAB_14006aebe;
        psVar16 = psVar16 + 1;
        sVar21 = *psVar16;
      } while (sVar21 != 0);
      lVar32 = 0;
LAB_14006aebe:
      uVar29 = param_2[6];
      uVar28 = (uVar29 - lVar32) - uVar30;
      local_328 = (undefined8 *)0x0;
      uStack_320 = 0;
      local_318 = 0;
      local_310 = 0;
      if (uVar30 <= uVar29) {
        if (uVar29 - uVar30 < uVar28) {
          uVar28 = uVar29 - uVar30;
        }
        if (7 < (ulonglong)param_2[7]) {
          psVar25 = *(short **)psVar25;
        }
        FUN_140003b50(&local_328,psVar25 + uVar30,uVar28);
        goto LAB_14006af04;
      }
      goto LAB_14006be1b;
    }
  }
  puVar17 = param_2;
  if (7 < (ulonglong)param_2[3]) {
    puVar17 = (undefined8 *)*param_2;
  }
  if (param_2[2] == 10) {
    pwVar11 = L"BACKGROUND";
    lVar22 = 10;
    do {
      if (*(wchar_t *)((longlong)(puVar17 + -0x2806a3a6) + (longlong)pwVar11) != *pwVar11) {
        iVar9 = 1;
        if ((ushort)*(wchar_t *)((longlong)(puVar17 + -0x2806a3a6) + (longlong)pwVar11) <
            (ushort)*pwVar11) {
          iVar9 = -1;
        }
        goto LAB_14006af6e;
      }
      pwVar11 = pwVar11 + 1;
      lVar22 = lVar22 + -1;
    } while (lVar22 != 0);
    iVar9 = 0;
LAB_14006af6e:
    if (iVar9 == 0) {
      psVar25 = (short *)(param_2 + 4);
      psVar16 = &DAT_140351d00;
      psVar26 = &DAT_140351d00;
      if (param_2[6] == 0) {
        FUN_1400034a0(&local_328,psVar25);
LAB_14006b044:
        FUN_140003010(*(longlong *)(param_1 + 0x28) + 0x178,&local_328);
        FUN_140002a40(&local_328);
        return 1;
      }
      psVar31 = psVar25;
      if (7 < (ulonglong)param_2[7]) {
        psVar31 = *(short **)psVar25;
      }
      sVar21 = 0x22;
      sVar8 = 0x22;
      do {
        if (*psVar31 == sVar8) {
          uVar30 = 1;
          goto LAB_14006afcf;
        }
        psVar26 = psVar26 + 1;
        sVar8 = *psVar26;
      } while (sVar8 != 0);
      uVar30 = 0;
LAB_14006afcf:
      psVar26 = psVar25;
      if (7 < (ulonglong)param_2[7]) {
        psVar26 = *(short **)psVar25;
      }
      do {
        if (psVar26[param_2[6] + -1] == sVar21) goto LAB_14006affe;
        psVar16 = psVar16 + 1;
        sVar21 = *psVar16;
      } while (sVar21 != 0);
      lVar32 = 0;
LAB_14006affe:
      uVar29 = param_2[6];
      uVar28 = (uVar29 - lVar32) - uVar30;
      local_328 = (undefined8 *)0x0;
      uStack_320 = 0;
      local_318 = 0;
      local_310 = 0;
      if (uVar30 <= uVar29) {
        if (uVar29 - uVar30 < uVar28) {
          uVar28 = uVar29 - uVar30;
        }
        if (7 < (ulonglong)param_2[7]) {
          psVar25 = *(short **)psVar25;
        }
        FUN_140003b50(&local_328,psVar25 + uVar30,uVar28);
        goto LAB_14006b044;
      }
      goto LAB_14006be1b;
    }
  }
  puVar17 = param_2;
  if (7 < (ulonglong)param_2[3]) {
    puVar17 = (undefined8 *)*param_2;
  }
  if (param_2[2] == 0xf) {
    pwVar11 = L"FIELDBACKGROUND";
    lVar22 = 0xf;
    do {
      if (*(wchar_t *)((longlong)(puVar17 + -0x2806a3a9) + (longlong)pwVar11) != *pwVar11) {
        iVar9 = 1;
        if ((ushort)*(wchar_t *)((longlong)(puVar17 + -0x2806a3a9) + (longlong)pwVar11) <
            (ushort)*pwVar11) {
          iVar9 = -1;
        }
        goto LAB_14006b0ae;
      }
      pwVar11 = pwVar11 + 1;
      lVar22 = lVar22 + -1;
    } while (lVar22 != 0);
    iVar9 = 0;
LAB_14006b0ae:
    if (iVar9 == 0) {
      psVar25 = (short *)(param_2 + 4);
      psVar16 = &DAT_140351d00;
      psVar26 = &DAT_140351d00;
      if (param_2[6] == 0) {
        FUN_1400034a0(&local_328,psVar25);
LAB_14006b184:
        FUN_140003010(*(longlong *)(param_1 + 0x28) + 0x1e8,&local_328);
        FUN_140002a40(&local_328);
        return 1;
      }
      psVar31 = psVar25;
      if (7 < (ulonglong)param_2[7]) {
        psVar31 = *(short **)psVar25;
      }
      sVar21 = 0x22;
      sVar8 = 0x22;
      do {
        if (*psVar31 == sVar8) {
          uVar30 = 1;
          goto LAB_14006b10f;
        }
        psVar26 = psVar26 + 1;
        sVar8 = *psVar26;
      } while (sVar8 != 0);
      uVar30 = 0;
LAB_14006b10f:
      psVar26 = psVar25;
      if (7 < (ulonglong)param_2[7]) {
        psVar26 = *(short **)psVar25;
      }
      do {
        if (psVar26[param_2[6] + -1] == sVar21) goto LAB_14006b13e;
        psVar16 = psVar16 + 1;
        sVar21 = *psVar16;
      } while (sVar21 != 0);
      lVar32 = 0;
LAB_14006b13e:
      uVar29 = param_2[6];
      uVar28 = (uVar29 - lVar32) - uVar30;
      local_328 = (undefined8 *)0x0;
      uStack_320 = 0;
      local_318 = 0;
      local_310 = 0;
      if (uVar30 <= uVar29) {
        if (uVar29 - uVar30 < uVar28) {
          uVar28 = uVar29 - uVar30;
        }
        if (7 < (ulonglong)param_2[7]) {
          psVar25 = *(short **)psVar25;
        }
        FUN_140003b50(&local_328,psVar25 + uVar30,uVar28);
        goto LAB_14006b184;
      }
      goto LAB_14006be1b;
    }
  }
  puVar17 = param_2;
  if (7 < (ulonglong)param_2[3]) {
    puVar17 = (undefined8 *)*param_2;
  }
  if (param_2[2] == 0xc) {
    pwVar11 = L"DIVLINECOLOR";
    lVar22 = 0xc;
    do {
      if (*(wchar_t *)((longlong)(puVar17 + -0x2806a3ad) + (longlong)pwVar11) != *pwVar11) {
        iVar9 = 1;
        if ((ushort)*(wchar_t *)((longlong)(puVar17 + -0x2806a3ad) + (longlong)pwVar11) <
            (ushort)*pwVar11) {
          iVar9 = -1;
        }
        goto LAB_14006b1ee;
      }
      pwVar11 = pwVar11 + 1;
      lVar22 = lVar22 + -1;
    } while (lVar22 != 0);
    iVar9 = 0;
LAB_14006b1ee:
    if (iVar9 == 0) {
      psVar25 = (short *)(param_2 + 4);
      psVar16 = &DAT_140351d00;
      psVar26 = &DAT_140351d00;
      if (param_2[6] == 0) {
        FUN_1400034a0(&local_328,psVar25);
LAB_14006b2c4:
        FUN_140003010(*(longlong *)(param_1 + 0x28) + 0x1c0,&local_328);
        FUN_140002a40(&local_328);
        return 1;
      }
      psVar31 = psVar25;
      if (7 < (ulonglong)param_2[7]) {
        psVar31 = *(short **)psVar25;
      }
      sVar21 = 0x22;
      sVar8 = 0x22;
      do {
        if (*psVar31 == sVar8) {
          uVar30 = 1;
          goto LAB_14006b24f;
        }
        psVar26 = psVar26 + 1;
        sVar8 = *psVar26;
      } while (sVar8 != 0);
      uVar30 = 0;
LAB_14006b24f:
      psVar26 = psVar25;
      if (7 < (ulonglong)param_2[7]) {
        psVar26 = *(short **)psVar25;
      }
      do {
        if (psVar26[param_2[6] + -1] == sVar21) goto LAB_14006b27e;
        psVar16 = psVar16 + 1;
        sVar21 = *psVar16;
      } while (sVar21 != 0);
      lVar32 = 0;
LAB_14006b27e:
      uVar29 = param_2[6];
      uVar28 = (uVar29 - lVar32) - uVar30;
      local_328 = (undefined8 *)0x0;
      uStack_320 = 0;
      local_318 = 0;
      local_310 = 0;
      if (uVar30 <= uVar29) {
        if (uVar29 - uVar30 < uVar28) {
          uVar28 = uVar29 - uVar30;
        }
        if (7 < (ulonglong)param_2[7]) {
          psVar25 = *(short **)psVar25;
        }
        FUN_140003b50(&local_328,psVar25 + uVar30,uVar28);
        goto LAB_14006b2c4;
      }
      goto LAB_14006be1b;
    }
  }
  puVar17 = param_2;
  if (7 < (ulonglong)param_2[3]) {
    puVar17 = (undefined8 *)*param_2;
  }
  if (param_2[2] == 7) {
    pwVar11 = L"REQUEST";
    lVar32 = 7;
    do {
      if (*(wchar_t *)((longlong)(puVar17 + -0x2806a3b1) + (longlong)pwVar11) != *pwVar11) {
        iVar9 = 1;
        if ((ushort)*(wchar_t *)((longlong)(puVar17 + -0x2806a3b1) + (longlong)pwVar11) <
            (ushort)*pwVar11) {
          iVar9 = -1;
        }
        goto LAB_14006b32e;
      }
      pwVar11 = pwVar11 + 1;
      lVar32 = lVar32 + -1;
    } while (lVar32 != 0);
    iVar9 = 0;
LAB_14006b32e:
    if (iVar9 == 0) {
      local_328 = (undefined8 *)0x0;
      uStack_320 = 0;
      local_318 = 0;
      psVar25 = (short *)(param_2 + 4);
      psVar16 = &DAT_140351d00;
      psVar26 = &DAT_140351d00;
      if (param_2[6] == 0) {
        FUN_1400034a0(&local_308,psVar25);
        uVar10 = 0x400000;
      }
      else {
        psVar31 = psVar25;
        if (7 < (ulonglong)param_2[7]) {
          psVar31 = *(short **)psVar25;
        }
        sVar21 = 0x22;
        sVar8 = 0x22;
        do {
          if (*psVar31 == sVar8) {
            uVar30 = 1;
            goto LAB_14006b3a1;
          }
          psVar26 = psVar26 + 1;
          sVar8 = *psVar26;
        } while (sVar8 != 0);
        uVar30 = 0;
LAB_14006b3a1:
        psVar26 = psVar25;
        if (7 < (ulonglong)param_2[7]) {
          psVar26 = *(short **)psVar25;
        }
        do {
          if (psVar26[param_2[6] + -1] == sVar21) {
            lVar32 = 1;
            goto LAB_14006b3d5;
          }
          psVar16 = psVar16 + 1;
          sVar21 = *psVar16;
        } while (sVar21 != 0);
        lVar32 = 0;
LAB_14006b3d5:
        uVar29 = param_2[6];
        uVar28 = (uVar29 - lVar32) - uVar30;
        local_308 = (undefined8 *)0x0;
        uStack_300 = 0;
        local_2f8 = 0;
        local_2f0 = 0;
        if (uVar29 < uVar30) {
                    /* WARNING: Subroutine does not return */
          FUN_140008620();
        }
        if (uVar29 - uVar30 < uVar28) {
          uVar28 = uVar29 - uVar30;
        }
        if (7 < (ulonglong)param_2[7]) {
          psVar25 = *(short **)psVar25;
        }
        FUN_140003b50(&local_308,psVar25 + uVar30,uVar28);
        uVar10 = 0xc00000;
      }
      lVar32 = FUN_140060010(&local_328,&local_308,0x20,2);
      FUN_140002a40(&local_308);
      if (lVar32 == 2) {
        puVar17 = local_328;
        if (7 < (ulonglong)local_328[3]) {
          puVar17 = (undefined8 *)*local_328;
        }
        if (local_328[2] == 0xe) {
          pwVar11 = L"ticks_per_beat";
          lVar32 = 0xe;
          do {
            if (*(wchar_t *)((longlong)(puVar17 + -0x2806a3b3) + (longlong)pwVar11) != *pwVar11)
            goto LAB_14006b4ab;
            pwVar11 = pwVar11 + 1;
            lVar32 = lVar32 + -1;
          } while (lVar32 != 0);
          plVar20 = local_328 + 4;
          if (7 < (ulonglong)local_328[7]) {
            plVar20 = (longlong *)*plVar20;
          }
          iVar9 = FUN_1402a8c84(plVar20);
          **(int **)(param_1 + 0x28) = iVar9 << 2;
        }
        else {
LAB_14006b4ab:
          puVar17 = local_328;
          if (7 < (ulonglong)local_328[3]) {
            puVar17 = (undefined8 *)*local_328;
          }
          if (local_328[2] == 9) {
            pwVar11 = L"metronome";
            lVar32 = 9;
            do {
              if (*(wchar_t *)((longlong)(puVar17 + -0x2806a3b7) + (longlong)pwVar11) != *pwVar11) {
                iVar9 = 1;
                if ((ushort)*(wchar_t *)((longlong)(puVar17 + -0x2806a3b7) + (longlong)pwVar11) <
                    (ushort)*pwVar11) {
                  iVar9 = -1;
                }
                goto LAB_14006b4f0;
              }
              pwVar11 = pwVar11 + 1;
              lVar32 = lVar32 + -1;
            } while (lVar32 != 0);
            iVar9 = 0;
LAB_14006b4f0:
            if (iVar9 == 0) {
              puVar13 = (ushort *)(local_328 + 4);
              uStack_2c0 = 0;
              local_2b8 = 0;
              local_2b0 = 7;
              local_2c8 = (undefined8 *******)0x0;
              local_308 = (undefined8 *)(CONCAT44(local_308._4_4_,uVar10) | 0x4000000);
              if (7 < (ulonglong)local_328[7]) {
                puVar13 = *(ushort **)puVar13;
              }
              puVar1 = puVar13 + local_328[6];
              for (; puVar13 != puVar1; puVar13 = puVar13 + 1) {
                uVar2 = *puVar13;
                iVar9 = uVar2 + 0x20;
                if (0x19 < (ushort)(uVar2 - 0x41)) {
                  iVar9 = CONCAT22((short)((uint)iVar9 >> 0x10),uVar2);
                }
                FUN_1400027d0(&local_2c8,iVar9);
              }
              uVar6 = FUN_140003590(&local_2c8);
              *(undefined1 *)(*(longlong *)(param_1 + 0x28) + 0x23a) = uVar6;
              FUN_140002a40(&local_2c8);
              goto LAB_14006b778;
            }
          }
          puVar17 = local_328;
          if (7 < (ulonglong)local_328[3]) {
            puVar17 = (undefined8 *)*local_328;
          }
          if (local_328[2] == 0xd) {
            pwVar11 = L"x_ug_tutorial";
            lVar32 = 0xd;
            do {
              if (*(wchar_t *)((longlong)(puVar17 + -0x2806a3ba) + (longlong)pwVar11) != *pwVar11) {
                iVar9 = 1;
                if ((ushort)*(wchar_t *)((longlong)(puVar17 + -0x2806a3ba) + (longlong)pwVar11) <
                    (ushort)*pwVar11) {
                  iVar9 = -1;
                }
                goto LAB_14006b5ce;
              }
              pwVar11 = pwVar11 + 1;
              lVar32 = lVar32 + -1;
            } while (lVar32 != 0);
            iVar9 = 0;
LAB_14006b5ce:
            if (iVar9 == 0) {
              puVar13 = (ushort *)(local_328 + 4);
              uStack_2c0 = 0;
              local_2b8 = 0;
              local_2b0 = 7;
              local_2c8 = (undefined8 *******)0x0;
              local_308 = (undefined8 *)(CONCAT44(local_308._4_4_,uVar10) | 0x8000000);
              if (7 < (ulonglong)local_328[7]) {
                puVar13 = *(ushort **)puVar13;
              }
              puVar1 = puVar13 + local_328[6];
              for (; puVar13 != puVar1; puVar13 = puVar13 + 1) {
                uVar2 = *puVar13;
                iVar9 = uVar2 + 0x20;
                if (0x19 < (ushort)(uVar2 - 0x41)) {
                  iVar9 = CONCAT22((short)((uint)iVar9 >> 0x10),uVar2);
                }
                FUN_1400027d0(&local_2c8,iVar9);
              }
              uVar6 = FUN_140003590(&local_2c8);
              *(undefined1 *)(*(longlong *)(param_1 + 0x28) + 0x238) = uVar6;
              FUN_140002a40(&local_2c8);
              lVar32 = *(longlong *)(param_1 + 0x28);
              if ((*(char *)(lVar32 + 0x238) != '\0') && (*(char *)(lVar32 + 0x23a) != '\0')) {
                *(undefined1 *)(lVar32 + 0x23a) = 0;
              }
              goto LAB_14006b778;
            }
          }
          puVar17 = local_328;
          if (7 < (ulonglong)local_328[3]) {
            puVar17 = (undefined8 *)*local_328;
          }
          if (local_328[2] == 0xd) {
            pwVar11 = L"preview_range";
            lVar32 = 0xd;
            do {
              if (*(wchar_t *)((longlong)(puVar17 + -0x2806a3be) + (longlong)pwVar11) != *pwVar11)
              goto LAB_14006b6c6;
              pwVar11 = pwVar11 + 1;
              lVar32 = lVar32 + -1;
            } while (lVar32 != 0);
          }
          else {
LAB_14006b6c6:
            puVar17 = local_328;
            if (7 < (ulonglong)local_328[3]) {
              puVar17 = (undefined8 *)*local_328;
            }
            if (local_328[2] != 0x12) goto LAB_14006b778;
            pwVar11 = L"x_ug_preview_range";
            lVar32 = 0x12;
            do {
              if (*(wchar_t *)((longlong)pwVar11 + (longlong)(puVar17 + -0x2806a3c2)) != *pwVar11)
              goto LAB_14006b778;
              pwVar11 = pwVar11 + 1;
              lVar32 = lVar32 + -1;
            } while (lVar32 != 0);
          }
          local_308 = (undefined8 *)0x0;
          uStack_300 = 0;
          local_2f8 = 0;
          lVar32 = FUN_140060010(&local_308,local_328 + 4,0x2c,2);
          if (lVar32 == 2) {
            puVar17 = local_308;
            if (7 < (ulonglong)local_308[3]) {
              puVar17 = (undefined8 *)*local_308;
            }
            uVar33 = FUN_1402ad1bc(puVar17);
            *(undefined8 *)(*(longlong *)(param_1 + 0x28) + 0x148) = uVar33;
            puVar17 = local_308 + 4;
            if (7 < (ulonglong)local_308[7]) {
              puVar17 = (undefined8 *)*puVar17;
            }
            uVar33 = FUN_1402ad1bc(puVar17);
            *(undefined8 *)(*(longlong *)(param_1 + 0x28) + 0x150) = uVar33;
          }
          FUN_14002b460(&local_308);
        }
      }
LAB_14006b778:
      FUN_14002b460(&local_328);
      return 1;
    }
  }
  puVar17 = param_2;
  if (7 < (ulonglong)param_2[3]) {
    puVar17 = (undefined8 *)*param_2;
  }
  if ((((ulonglong)param_2[2] < 3) ||
      (lVar32 = (longlong)puVar17 + param_2[2] * 2,
      lVar22 = thunk_FUN_1400f0fb0(puVar17,lVar32,&DAT_140351788,3), lVar22 == lVar32)) ||
     (lVar22 - (longlong)puVar17 >> 1 != 0)) {
    puVar17 = param_2;
    if (7 < (ulonglong)param_2[3]) {
      puVar17 = (undefined8 *)*param_2;
    }
    if ((((ulonglong)param_2[2] < 3) ||
        (lVar32 = (longlong)puVar17 + param_2[2] * 2,
        lVar22 = thunk_FUN_1400f0fb0(puVar17,lVar32,&DAT_1403517a0,3), lVar22 == lVar32)) ||
       (lVar22 - (longlong)puVar17 >> 1 != 0)) {
      uVar33 = 0;
    }
    else {
      local_308 = (undefined8 *)0x0;
      uStack_300 = 0;
      local_2f8 = 0;
      local_368 = (ushort *******)0x0;
      uStack_360 = 0;
      local_358 = 0;
      local_350 = 0;
      if ((ulonglong)param_2[2] < 3) {
                    /* WARNING: Subroutine does not return */
        FUN_140008620();
      }
      uVar29 = param_2[2] - 3;
      uVar30 = 2;
      if (uVar29 < 2) {
        uVar30 = uVar29;
      }
      puVar17 = param_2;
      if (7 < (ulonglong)param_2[3]) {
        puVar17 = (undefined8 *)*param_2;
      }
      FUN_140003b50(&local_368,(longlong)puVar17 + 6,uVar30);
      pppppppuVar23 = (ushort *******)&local_368;
      if (7 < local_350) {
        pppppppuVar23 = local_368;
      }
      iVar9 = 0;
      uVar2 = *(ushort *)pppppppuVar23;
      while (uVar2 != 0) {
        if ((uVar2 < 0x30) || (0x39 < *(ushort *)pppppppuVar23)) {
          uVar2 = *(ushort *)pppppppuVar23;
          if ((ushort)(uVar2 - 0x61) < 0x1a) {
            iVar9 = iVar9 * 0x24 + -0x57;
          }
          else {
            if (0x19 < (ushort)(uVar2 - 0x41)) goto LAB_14006ba6f;
            iVar9 = iVar9 * 0x24 + -0x37;
          }
          iVar9 = iVar9 + (uint)uVar2;
        }
        else {
          iVar9 = (uint)*(ushort *)pppppppuVar23 + (iVar9 * 9 + -0xc) * 4;
        }
LAB_14006ba6f:
        pppppppuVar23 = (ushort *******)((longlong)pppppppuVar23 + 2);
        uVar2 = *(ushort *)pppppppuVar23;
      }
      FUN_140002a40(&local_368);
      FUN_14006e320(local_128,
                    L"[\\s]*([\\d]+)[\\s]*?\'[\\s]*([\\d]+)[\\s]*?:[\\s]*?(-?[\\d]+(\\.[\\d]+)?)[\\s]*"
                   );
      FUN_140060010(&local_308,param_2 + 4,0x2c,0);
      uVar30 = uStack_300;
      for (lVar32 = (longlong)local_308; lVar32 != uVar30; lVar32 = lVar32 + 0x20) {
        FUN_1400034a0(&local_2c8,lVar32);
        FUN_1402d2e00(local_2a8,0,0x180);
        local_278 = 0;
        local_270 = 0;
        local_268 = 0;
        local_260 = 0;
        local_258 = 0;
        local_250 = 0;
        local_248 = 0;
        local_240 = 0;
        local_238 = 0;
        local_230 = 0;
        local_228 = 0;
        local_220 = 0;
        local_218 = 0;
        local_210 = 0;
        local_208 = 0;
        local_200 = 0;
        local_1f8 = 0;
        local_1f0 = 0;
        local_1e8 = 0;
        local_1e0 = 0;
        local_1d8 = 0;
        local_1b0 = 0;
        local_1a8 = 0;
        lStack_1a0 = 0;
        local_198 = 0;
        uStack_190 = 0;
        local_188 = 0;
        local_180 = 0;
        local_178 = 0;
        uStack_170 = 0;
        local_168 = 0;
        local_158 = 0;
        local_150 = 0;
        local_148 = 0;
        local_140 = 0;
        local_138 = 0;
        local_130 = 0;
        pppppppuVar24 = &local_2c8;
        if (7 < local_2b0) {
          pppppppuVar24 = local_2c8;
        }
        lVar22 = -1;
        do {
          lVar22 = lVar22 + 1;
        } while (*(short *)((longlong)pppppppuVar24 + lVar22 * 2) != 0);
        local_398 = local_2a8;
        cVar7 = FUN_140075190(local_128,0,(longlong)pppppppuVar24 + lVar22 * 2,pppppppuVar24);
        if ((cVar7 != '\0') && (3 < (ulonglong)((lStack_1a0 - local_1a8) / 0x18))) {
          local_328 = (undefined8 *)CONCAT44(local_328._4_4_,iVar9);
          puVar17 = (undefined8 *)FUN_14006e230(local_1a8 + 0x18,local_348);
          if (7 < (ulonglong)puVar17[3]) {
            puVar17 = (undefined8 *)*puVar17;
          }
          uVar10 = FUN_1402a8c84(puVar17);
          local_328 = (undefined8 *)CONCAT44(uVar10,(undefined4)local_328);
          FUN_140002a40(local_348);
          puVar17 = (undefined8 *)FUN_14006e230(local_1a8 + 0x30,local_348);
          if (7 < (ulonglong)puVar17[3]) {
            puVar17 = (undefined8 *)*puVar17;
          }
          uVar10 = FUN_1402a8c84(puVar17);
          uStack_320 = CONCAT44(uStack_320._4_4_,uVar10);
          FUN_140002a40(local_348);
          puVar17 = (undefined8 *)FUN_14006e230(local_1a8 + 0x48,local_348);
          if (7 < (ulonglong)puVar17[3]) {
            puVar17 = (undefined8 *)*puVar17;
          }
          local_318 = FUN_1402ad1bc(puVar17);
          FUN_140002a40(local_348);
          puVar4 = *(undefined4 **)(param_1 + 0x80);
          if (puVar4 == *(undefined4 **)(param_1 + 0x88)) {
            FUN_140075850(param_1 + 0x78,puVar4,&local_328);
          }
          else {
            *puVar4 = (undefined4)local_328;
            puVar4[1] = local_328._4_4_;
            puVar4[2] = (undefined4)uStack_320;
            puVar4[3] = uStack_320._4_4_;
            *(undefined8 *)(puVar4 + 4) = local_318;
            *(longlong *)(param_1 + 0x80) = *(longlong *)(param_1 + 0x80) + 0x18;
          }
        }
        if (local_140 != 0) {
          FUN_1402ad344();
        }
        if (local_158 != 0) {
          FUN_1402ad344();
        }
        FUN_140031e40(&local_1a8);
        if (local_1e8 != 0) {
          FUN_1402ad344();
        }
        if (local_200 != 0) {
          FUN_1402ad344();
        }
        if (local_218 != 0) {
          FUN_1402ad344();
        }
        if (local_230 != 0) {
          FUN_1402ad344();
        }
        if (local_248 != 0) {
          FUN_1402ad344();
        }
        if (local_260 != 0) {
          FUN_1402ad344();
        }
        if (local_278 != 0) {
          FUN_1402ad344();
        }
        FUN_140002a40(&local_2c8);
      }
      FUN_14006e560(local_128);
      FUN_14002b460(&local_308);
      uVar33 = 1;
    }
  }
  else {
    puVar17 = (undefined8 *)(param_1 + 0x50);
    plVar20 = param_2 + 4;
    if (7 < (ulonglong)param_2[7]) {
      plVar20 = (longlong *)*plVar20;
    }
    uVar33 = FUN_1402ad1bc(plVar20);
    local_388 = (ushort *******)0x0;
    uStack_380 = 0;
    local_378 = 0;
    local_370 = 0;
    if ((ulonglong)param_2[2] < 3) {
LAB_14006be1b:
                    /* WARNING: Subroutine does not return */
      FUN_140008620();
    }
    uVar29 = param_2[2] - 3;
    uVar30 = 2;
    if (uVar29 < 2) {
      uVar30 = uVar29;
    }
    if (7 < (ulonglong)param_2[3]) {
      param_2 = (undefined8 *)*param_2;
    }
    FUN_140003b50(&local_388,(longlong)param_2 + 6,uVar30);
    pppppppuVar23 = (ushort *******)&local_388;
    if (7 < local_370) {
      pppppppuVar23 = local_388;
    }
    iVar9 = 0;
    uVar2 = *(ushort *)pppppppuVar23;
    while (uVar2 != 0) {
      if ((uVar2 < 0x30) || (0x39 < *(ushort *)pppppppuVar23)) {
        uVar2 = *(ushort *)pppppppuVar23;
        if ((ushort)(uVar2 - 0x61) < 0x1a) {
          iVar9 = iVar9 * 0x24 + -0x57;
        }
        else {
          if (0x19 < (ushort)(uVar2 - 0x41)) goto LAB_14006b8a0;
          iVar9 = iVar9 * 0x24 + -0x37;
        }
        iVar9 = iVar9 + (uint)uVar2;
      }
      else {
        iVar9 = (uint)*(ushort *)pppppppuVar23 + (iVar9 * 9 + -0xc) * 4;
      }
LAB_14006b8a0:
      pppppppuVar23 = (ushort *******)((longlong)pppppppuVar23 + 2);
      uVar2 = *(ushort *)pppppppuVar23;
    }
    puVar15 = (undefined8 *)*puVar17;
    puVar14 = (undefined8 *)puVar15[1];
    uStack_320 = uStack_320 & 0xffffffff00000000;
    cVar7 = *(char *)((longlong)puVar14 + 0x19);
    local_328 = puVar14;
    while (puVar5 = puVar14, cVar7 == '\0') {
      uStack_320._4_4_ = (uint)(uStack_320 >> 0x20);
      if (*(int *)(puVar5 + 4) < iVar9) {
        uStack_320 = (ulonglong)uStack_320._4_4_ << 0x20;
        puVar14 = (undefined8 *)puVar5[2];
      }
      else {
        uStack_320 = CONCAT44(uStack_320._4_4_,1);
        puVar14 = (undefined8 *)*puVar5;
        puVar15 = puVar5;
      }
      cVar7 = *(char *)((longlong)puVar14 + 0x19);
      local_328 = puVar5;
    }
    if ((*(char *)((longlong)puVar15 + 0x19) == '\0') && (*(int *)(puVar15 + 4) <= iVar9)) {
      puVar15[5] = uVar33;
    }
    else {
      if (*(longlong *)(param_1 + 0x58) == 0x555555555555555) {
                    /* WARNING: Subroutine does not return */
        FUN_140008790();
      }
      uVar3 = *puVar17;
      uStack_300 = 0;
      local_308 = puVar17;
      puVar15 = (undefined8 *)FUN_1400f3188(0x30);
      *(int *)(puVar15 + 4) = iVar9;
      puVar15[5] = uVar33;
      *puVar15 = uVar3;
      puVar15[1] = uVar3;
      puVar15[2] = uVar3;
      *(undefined2 *)(puVar15 + 3) = 0;
      local_308 = local_328;
      uStack_300 = uStack_320;
      FUN_140007ce0(puVar17,&local_308,puVar15);
    }
    FUN_140002a40(&local_388);
    uVar33 = 1;
  }
  return uVar33;
}


=== FUN_14006bfb0 14006bfb0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Type propagation algorithm not settling */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 FUN_14006bfb0(longlong param_1,undefined8 *param_2)

{
  int *piVar1;
  short sVar2;
  ushort uVar3;
  undefined4 *puVar4;
  double dVar5;
  uint uVar6;
  undefined4 uVar7;
  int iVar8;
  ulonglong uVar9;
  undefined8 *puVar10;
  uint uVar11;
  wchar_t *pwVar12;
  short *******pppppppsVar13;
  longlong *******ppppppplVar14;
  longlong *plVar15;
  ulonglong uVar16;
  int iVar17;
  int iVar18;
  longlong lVar19;
  ushort *******pppppppuVar20;
  longlong *plVar21;
  int iVar22;
  uint uVar23;
  undefined8 uVar24;
  ulonglong uVar25;
  ushort *puVar26;
  int iVar27;
  undefined4 uVar28;
  undefined4 uVar29;
  undefined1 auStack_198 [32];
  int local_178;
  int local_174;
  longlong *local_170;
  short *******local_168;
  undefined8 uStack_160;
  undefined8 local_158;
  ulonglong local_150;
  ushort *******local_148;
  undefined8 uStack_140;
  undefined8 local_138;
  ulonglong local_130;
  ushort *******local_128;
  undefined8 uStack_120;
  undefined8 local_118;
  ulonglong local_110;
  ushort *******local_108;
  undefined8 uStack_100;
  undefined8 local_f8;
  ulonglong local_f0;
  ushort *******local_e8;
  undefined8 uStack_e0;
  undefined8 local_d8;
  ulonglong local_d0;
  ushort *******local_c8;
  undefined8 uStack_c0;
  undefined8 local_b8;
  ulonglong local_b0;
  ushort local_a8 [4];
  longlong *******local_a0;
  undefined8 uStack_98;
  undefined8 local_90;
  ulonglong local_88;
  longlong local_80;
  longlong *plStack_78;
  undefined4 local_70;
  undefined2 local_6c;
  ulonglong local_68;
  
  local_68 = DAT_1403f19c0 ^ (ulonglong)auStack_198;
  uVar16 = param_2[3];
  puVar10 = param_2;
  if (7 < uVar16) {
    puVar10 = (undefined8 *)*param_2;
  }
  if (param_2[2] == 7) {
    pwVar12 = L"HISPEED";
    lVar19 = 7;
    do {
      if (*(wchar_t *)((longlong)pwVar12 + (longlong)(puVar10 + -0x2806a3da)) != *pwVar12)
      goto LAB_14006c074;
      pwVar12 = pwVar12 + 1;
      lVar19 = lVar19 + -1;
    } while (lVar19 != 0);
    plVar21 = param_2 + 4;
    if (7 < (ulonglong)param_2[7]) {
      plVar21 = (longlong *)*plVar21;
    }
    uVar7 = FUN_1402a8c84(plVar21);
    *(undefined4 *)(param_1 + 0x90) = uVar7;
  }
  else {
LAB_14006c074:
    puVar10 = param_2;
    if (7 < uVar16) {
      puVar10 = (undefined8 *)*param_2;
    }
    if (param_2[2] == 7) {
      pwVar12 = L"NOSPEED";
      lVar19 = 7;
      do {
        if (*(wchar_t *)((longlong)pwVar12 + (longlong)(puVar10 + -0x2806a3dc)) != *pwVar12)
        goto LAB_14006c0a5;
        pwVar12 = pwVar12 + 1;
        lVar19 = lVar19 + -1;
      } while (lVar19 != 0);
    }
    else {
LAB_14006c0a5:
      puVar10 = param_2;
      if (7 < uVar16) {
        puVar10 = (undefined8 *)*param_2;
      }
      if (param_2[2] == 9) {
        pwVar12 = L"MEASUREBS";
        lVar19 = 9;
        do {
          if (*(wchar_t *)((longlong)pwVar12 + (longlong)(puVar10 + -0x2806a3de)) != *pwVar12)
          goto LAB_14006c0f8;
          pwVar12 = pwVar12 + 1;
          lVar19 = lVar19 + -1;
        } while (lVar19 != 0);
        plVar21 = param_2 + 4;
        if (7 < (ulonglong)param_2[7]) {
          plVar21 = (longlong *)*plVar21;
        }
        uVar7 = FUN_1402a8c84(plVar21);
        *(undefined4 *)(param_1 + 0x94) = uVar7;
      }
      else {
LAB_14006c0f8:
        puVar10 = param_2;
        if (7 < uVar16) {
          puVar10 = (undefined8 *)*param_2;
        }
        if (param_2[2] != 9) {
LAB_14006c156:
          local_168 = (short *******)0x0;
          uStack_160 = 0;
          local_158 = 0;
          local_150 = 0;
          uVar24 = 3;
          if ((ulonglong)param_2[2] < 3) {
            uVar24 = param_2[2];
          }
          puVar10 = param_2;
          if (7 < uVar16) {
            puVar10 = (undefined8 *)*param_2;
          }
          FUN_140003b50(&local_168,puVar10,uVar24);
          pppppppsVar13 = (short *******)&local_168;
          if (7 < local_150) {
            pppppppsVar13 = local_168;
          }
          sVar2 = *(short *)pppppppsVar13;
          while (sVar2 != 0) {
            if (10 < (ushort)(sVar2 - 0x30U)) {
              FUN_140002a40(&local_168);
              return 0;
            }
            pppppppsVar13 = (short *******)((longlong)pppppppsVar13 + 2);
            sVar2 = *(short *)pppppppsVar13;
          }
          FUN_140002a40(&local_168);
          local_a0 = (longlong *******)0x0;
          uStack_98 = (longlong *)0x0;
          local_90 = 0;
          local_88 = 0;
          uVar24 = 3;
          if ((ulonglong)param_2[2] < 3) {
            uVar24 = param_2[2];
          }
          puVar10 = param_2;
          if (7 < (ulonglong)param_2[3]) {
            puVar10 = (undefined8 *)*param_2;
          }
          FUN_140003b50(&local_a0,puVar10,uVar24);
          ppppppplVar14 = (longlong *******)&local_a0;
          if (7 < local_88) {
            ppppppplVar14 = local_a0;
          }
          iVar22 = *(int *)(param_1 + 0x94);
          iVar8 = FUN_1402a8c84(ppppppplVar14);
          iVar22 = iVar22 + iVar8;
          local_170 = (longlong *)CONCAT44(local_170._4_4_,iVar22);
          FUN_140002a40(&local_a0);
          local_148 = (ushort *******)0x0;
          uStack_140 = 0;
          local_138 = 0;
          local_130 = 0;
          if (3 < (ulonglong)param_2[2]) {
            puVar10 = param_2;
            if (7 < (ulonglong)param_2[3]) {
              puVar10 = (undefined8 *)*param_2;
            }
            FUN_140003b50(&local_148,puVar10 + 1,param_2[2] != 4);
            pppppppuVar20 = (ushort *******)&local_148;
            if (7 < local_130) {
              pppppppuVar20 = local_148;
            }
            iVar8 = 0;
            uVar3 = *(ushort *)pppppppuVar20;
            while (uVar3 != 0) {
              if ((uVar3 < 0x30) || (0x39 < *(ushort *)pppppppuVar20)) {
                uVar3 = *(ushort *)pppppppuVar20;
                if ((ushort)(uVar3 - 0x61) < 0x1a) {
                  iVar8 = iVar8 * 0x24 + -0x57;
                }
                else {
                  if (0x19 < (ushort)(uVar3 - 0x41)) goto LAB_14006c303;
                  iVar8 = iVar8 * 0x24 + -0x37;
                }
                iVar8 = iVar8 + (uint)uVar3;
              }
              else {
                iVar8 = (uint)*(ushort *)pppppppuVar20 + (iVar8 * 9 + -0xc) * 4;
              }
LAB_14006c303:
              pppppppuVar20 = (ushort *******)((longlong)pppppppuVar20 + 2);
              uVar3 = *(ushort *)pppppppuVar20;
            }
            FUN_140002a40(&local_148);
            local_128 = (ushort *******)0x0;
            uStack_120 = 0;
            local_118 = 0;
            local_110 = 0;
            if (2 < (ulonglong)param_2[2]) {
              puVar10 = param_2;
              if (7 < (ulonglong)param_2[3]) {
                puVar10 = (undefined8 *)*param_2;
              }
              FUN_140003b50(&local_128,(longlong)puVar10 + 6);
              pppppppuVar20 = (ushort *******)&local_128;
              if (7 < local_110) {
                pppppppuVar20 = local_128;
              }
              iVar27 = 0;
              uVar3 = *(ushort *)pppppppuVar20;
              while (uVar3 != 0) {
                if ((uVar3 < 0x30) || (0x39 < *(ushort *)pppppppuVar20)) {
                  uVar3 = *(ushort *)pppppppuVar20;
                  if ((ushort)(uVar3 - 0x61) < 0x1a) {
                    iVar27 = iVar27 * 0x24 + -0x57;
                  }
                  else {
                    if (0x19 < (ushort)(uVar3 - 0x41)) goto LAB_14006c3d1;
                    iVar27 = iVar27 * 0x24 + -0x37;
                  }
                  iVar27 = iVar27 + (uint)uVar3;
                }
                else {
                  iVar27 = (uint)*(ushort *)pppppppuVar20 + (iVar27 * 9 + -0xc) * 4;
                }
LAB_14006c3d1:
                pppppppuVar20 = (ushort *******)((longlong)pppppppuVar20 + 2);
                uVar3 = *(ushort *)pppppppuVar20;
              }
              FUN_140002a40(&local_128);
              if ((iVar27 == 0) && (iVar8 == 2)) {
                local_170 = (longlong *)FUN_1400f3188(0x40);
                if (local_170 == (longlong *)0x0) {
                  plVar21 = (longlong *)0x0;
                }
                else {
                  *local_170 = 0;
                  local_170[1] = 0;
                  *(undefined4 *)(local_170 + 1) = 1;
                  *(undefined4 *)((longlong)local_170 + 0xc) = 1;
                  *local_170 = (longlong)std::_Ref_count_obj2<ChuniChartEventBeatChange>::vftable;
                  local_170[2] = 0;
                  local_170[3] = 0;
                  local_170[4] = 0;
                  local_170[5] = 0;
                  local_170[6] = 0;
                  local_170[7] = 0;
                  *(undefined4 *)(local_170 + 3) = 0;
                  local_170[4] = 0;
                  local_170[5] = 0;
                  local_170[2] = (longlong)ChuniChartEventBeatChange::vftable;
                  local_170[6] = 0;
                  *(undefined4 *)(local_170 + 7) = 1;
                  plVar21 = local_170;
                }
                *(int *)(plVar21 + 6) = iVar22;
                plVar15 = param_2 + 4;
                if (7 < (ulonglong)param_2[7]) {
                  plVar15 = (longlong *)*plVar15;
                }
                local_a0 = (longlong *******)(plVar21 + 2);
                uStack_98 = plVar21;
                dVar5 = (double)FUN_1402ad1bc(plVar15);
                dVar5 = floor(dVar5 * DAT_140398650 * _DAT_140398748);
                iVar22 = (int)dVar5;
                if (iVar22 == 0) {
                  iVar22 = 0;
                  uVar7 = 4;
                }
                else {
                  iVar8 = iVar22;
                  iVar27 = 0x400;
                  if (iVar22 < 0x400) {
                    iVar8 = 0x400;
                    iVar27 = iVar22;
                  }
                  iVar17 = iVar8 % iVar27;
                  while (iVar17 != 0) {
                    iVar18 = iVar8 % iVar27;
                    iVar17 = iVar27 % iVar18;
                    iVar8 = iVar27;
                    iVar27 = iVar18;
                  }
                  iVar8 = (int)(0x400 / (longlong)iVar27);
                  if (iVar8 == 1) {
                    iVar27 = (int)((iVar27 >> 0x1f & 3U) + iVar27) >> 2;
                  }
                  else if (iVar8 == 2) {
                    iVar27 = iVar27 / 2;
                  }
                  iVar22 = iVar22 / iVar27;
                  uVar7 = (undefined4)(0x400 / (longlong)iVar27);
                }
                *(int *)((longlong)plVar21 + 0x34) = iVar22;
                *(undefined4 *)(plVar21 + 7) = uVar7;
                lVar19 = *(longlong *)(param_1 + 0x28);
                puVar10 = *(undefined8 **)(lVar19 + 0x378);
                if (puVar10 == *(undefined8 **)(lVar19 + 0x380)) {
                  FUN_1400207a0(lVar19 + 0x370,puVar10,&local_a0);
                  plVar21 = uStack_98;
                }
                else {
                  *puVar10 = 0;
                  puVar10[1] = 0;
                  if (plVar21 != (longlong *)0x0) {
                    LOCK();
                    *(int *)(plVar21 + 1) = (int)plVar21[1] + 1;
                    UNLOCK();
                  }
                  *puVar10 = plVar21 + 2;
                  puVar10[1] = plVar21;
                  *(longlong *)(lVar19 + 0x378) = *(longlong *)(lVar19 + 0x378) + 0x10;
                }
                if (plVar21 == (longlong *)0x0) {
                  return 1;
                }
                LOCK();
                plVar15 = plVar21 + 1;
                lVar19 = *plVar15;
                *(int *)plVar15 = (int)*plVar15 + -1;
                UNLOCK();
                if ((int)lVar19 != 1) {
                  return 1;
                }
                (**(code **)*plVar21)(plVar21);
                LOCK();
                piVar1 = (int *)((longlong)plVar21 + 0xc);
                iVar22 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar22 == 1) {
                  (**(code **)(*plVar21 + 8))(plVar21);
                  return 1;
                }
                return 1;
              }
              iVar22 = *(int *)(param_2 + 6) / 2;
              local_70 = 0;
              local_6c = 0;
              local_174 = 0;
              if (iVar22 < 1) {
                return 1;
              }
              uVar7 = (undefined4)DAT_140398678;
              uVar29 = (undefined4)DAT_1403986e0;
              local_178 = iVar22;
              while( true ) {
                puVar10 = param_2 + 4;
                uVar16 = (ulonglong)(local_174 * 2);
                if ((ulonglong)param_2[6] < uVar16) break;
                uVar9 = param_2[6] - uVar16;
                uVar25 = 2;
                if (uVar9 < 2) {
                  uVar25 = uVar9;
                }
                if (7 < (ulonglong)param_2[7]) {
                  puVar10 = (undefined8 *)*puVar10;
                }
                FUN_1402d2760(&local_70,(longlong)puVar10 + uVar16 * 2,uVar25 * 2);
                uVar6 = local_70;
                uVar3 = local_70._2_2_;
                uVar23 = local_70 & 0xffff;
                if ((uVar23 != 0x30) || (local_70._2_2_ != (ushort)local_70)) {
                  if ((iVar27 == 0) && (iVar8 == 8)) {
                    local_a0 = (longlong *******)CONCAT44(local_174,(int)local_170);
                    uStack_98 = (longlong *)CONCAT44(uStack_98._4_4_,iVar22);
                    puVar26 = (ushort *)&local_70;
                    iVar17 = 0;
                    uVar3 = (ushort)local_70;
                    while (uVar3 != 0) {
                      if ((uVar3 < 0x30) || (0x39 < *puVar26)) {
                        uVar3 = *puVar26;
                        if ((ushort)(uVar3 - 0x61) < 0x1a) {
                          iVar17 = iVar17 * 0x24 + -0x57;
                        }
                        else {
                          if (0x19 < (ushort)(uVar3 - 0x41)) goto LAB_14006c6ce;
                          iVar17 = iVar17 * 0x24 + -0x37;
                        }
                        iVar17 = iVar17 + (uint)uVar3;
                      }
                      else {
                        iVar17 = (uint)*puVar26 + (iVar17 * 9 + -0xc) * 4;
                      }
LAB_14006c6ce:
                      puVar26 = puVar26 + 1;
                      uVar3 = *puVar26;
                    }
                    uStack_98 = (longlong *)CONCAT44(iVar17,iVar22);
                    puVar4 = *(undefined4 **)(param_1 + 0x68);
                    if (puVar4 == *(undefined4 **)(param_1 + 0x70)) {
                      FUN_14003cb70(param_1 + 0x60,puVar4,&local_a0);
                    }
                    else {
                      *puVar4 = (int)local_170;
                      puVar4[1] = local_174;
                      puVar4[2] = iVar22;
                      puVar4[3] = iVar17;
                      *(longlong *)(param_1 + 0x68) = *(longlong *)(param_1 + 0x68) + 0x10;
                    }
                  }
                  else {
                    local_80 = 0;
                    plStack_78 = (longlong *)0x0;
                    FUN_14006ea40(&local_80);
                    lVar19 = local_80;
                    *(undefined4 *)(local_80 + 0x88) = local_170._0_4_;
                    *(int *)(local_80 + 0x8c) = local_174;
                    *(int *)(local_80 + 0x90) = local_178;
                    *(int *)(local_80 + 0x38) = iVar8;
                    *(undefined4 *)(local_80 + 0x24) = 0;
                    local_a8[1] = 0;
                    local_a8[0] = uVar3;
                    puVar26 = local_a8;
                    uVar11 = 0;
                    while (uVar3 != 0) {
                      if ((uVar3 < 0x30) || (0x39 < *puVar26)) {
                        uVar3 = *puVar26;
                        if ((ushort)(uVar3 - 0x61) < 0x1a) {
                          iVar22 = uVar11 * 0x24 + -0x57;
                        }
                        else {
                          if (0x19 < (ushort)(uVar3 - 0x41)) goto LAB_14006c7a8;
                          iVar22 = uVar11 * 0x24 + -0x37;
                        }
                        uVar11 = iVar22 + (uint)uVar3;
                      }
                      else {
                        uVar11 = (uint)*puVar26 + (uVar11 * 9 + -0xc) * 4;
                      }
LAB_14006c7a8:
                      puVar26 = puVar26 + 1;
                      uVar3 = *puVar26;
                    }
                    uVar28 = FUN_1402ad848(SUB84((double)uVar11,0),uVar7);
                    dVar5 = (double)FUN_1402ad80c(uVar28,uVar29);
                    *(int *)(lVar19 + 0x3c) = (int)dVar5;
                    *(undefined4 *)(lVar19 + 0x50) = *(undefined4 *)(param_1 + 0x90);
                    if (iVar27 == 1) {
                      switch(uVar6 & 0xffff) {
                      case 0x31:
                        *(undefined4 *)(lVar19 + 0x24) = 1;
                        break;
                      case 0x32:
                        *(undefined4 *)(lVar19 + 0x24) = 2;
                        *(undefined4 *)(lVar19 + 0x2c) = 2;
                        break;
                      case 0x33:
                        *(undefined4 *)(lVar19 + 0x24) = 3;
                        break;
                      case 0x34:
                        *(undefined4 *)(lVar19 + 0x24) = 4;
                        break;
                      case 0x35:
                        *(undefined4 *)(lVar19 + 0x24) = 2;
                        *(undefined4 *)(lVar19 + 0x2c) = 4;
                        break;
                      case 0x36:
                        *(undefined4 *)(lVar19 + 0x24) = 2;
                        *(undefined4 *)(lVar19 + 0x2c) = 3;
                      }
                    }
                    else {
                      uVar11 = uVar6 & 0xffff;
                      if (iVar27 == 2) {
                        if (uVar11 == 0x31) {
                          *(undefined4 *)(lVar19 + 0x24) = 5;
                          *(undefined4 *)(lVar19 + 0x28) = 1;
                        }
                        else if (uVar11 == 0x32) {
                          *(undefined4 *)(lVar19 + 0x24) = 5;
                          *(undefined4 *)(lVar19 + 0x28) = 5;
                        }
                        local_108 = (ushort *******)0x0;
                        uStack_100 = 0;
                        local_f8 = 0;
                        local_f0 = 0;
                        if ((ulonglong)param_2[2] < 5) {
LAB_14006cd00:
                    /* WARNING: Subroutine does not return */
                          FUN_140008620();
                        }
                        puVar10 = param_2;
                        if (7 < (ulonglong)param_2[3]) {
                          puVar10 = (undefined8 *)*param_2;
                        }
                        FUN_140003b50(&local_108,(longlong)puVar10 + 10,param_2[2] != 5);
                        pppppppuVar20 = (ushort *******)&local_108;
                        if (7 < local_f0) {
                          pppppppuVar20 = local_108;
                        }
                        iVar22 = 0;
                        uVar3 = *(ushort *)pppppppuVar20;
                        while (uVar3 != 0) {
                          if ((uVar3 < 0x30) || (0x39 < *(ushort *)pppppppuVar20)) {
                            uVar3 = *(ushort *)pppppppuVar20;
                            if ((ushort)(uVar3 - 0x61) < 0x1a) {
                              iVar22 = iVar22 * 0x24 + -0x57;
                            }
                            else {
                              if (0x19 < (ushort)(uVar3 - 0x41)) goto LAB_14006c940;
                              iVar22 = iVar22 * 0x24 + -0x37;
                            }
                            iVar22 = iVar22 + (uint)uVar3;
                          }
                          else {
                            iVar22 = (uint)*(ushort *)pppppppuVar20 + (iVar22 * 9 + -0xc) * 4;
                          }
LAB_14006c940:
                          pppppppuVar20 = (ushort *******)((longlong)pppppppuVar20 + 2);
                          uVar3 = *(ushort *)pppppppuVar20;
                        }
                        *(int *)(lVar19 + 0x98) = iVar22;
                        FUN_140002a40(&local_108);
                      }
                      else if (iVar27 == 3) {
                        if (uVar11 == 0x31) {
                          *(undefined4 *)(lVar19 + 0x24) = 6;
                          *(undefined4 *)(lVar19 + 0x28) = 1;
                        }
                        else if (uVar11 == 0x32) {
                          *(undefined4 *)(lVar19 + 0x24) = 6;
                          *(undefined4 *)(lVar19 + 0x28) = 5;
                        }
                        else if (uVar11 == 0x33) {
                          *(undefined4 *)(lVar19 + 0x24) = 6;
                          *(undefined4 *)(lVar19 + 0x28) = 2;
                        }
                        else if (uVar11 == 0x34) {
                          *(undefined4 *)(lVar19 + 0x24) = 6;
                          *(undefined4 *)(lVar19 + 0x28) = 4;
                        }
                        else if (uVar11 == 0x35) {
                          *(undefined4 *)(lVar19 + 0x24) = 6;
                          *(undefined4 *)(lVar19 + 0x28) = 3;
                        }
                        local_e8 = (ushort *******)0x0;
                        uStack_e0 = 0;
                        local_d8 = 0;
                        local_d0 = 0;
                        if ((ulonglong)param_2[2] < 5) goto LAB_14006cd00;
                        puVar10 = param_2;
                        if (7 < (ulonglong)param_2[3]) {
                          puVar10 = (undefined8 *)*param_2;
                        }
                        FUN_140003b50(&local_e8,(longlong)puVar10 + 10,param_2[2] != 5);
                        pppppppuVar20 = (ushort *******)&local_e8;
                        if (7 < local_d0) {
                          pppppppuVar20 = local_e8;
                        }
                        iVar22 = 0;
                        uVar3 = *(ushort *)pppppppuVar20;
                        while (uVar3 != 0) {
                          if ((uVar3 < 0x30) || (0x39 < *(ushort *)pppppppuVar20)) {
                            uVar3 = *(ushort *)pppppppuVar20;
                            if ((ushort)(uVar3 - 0x61) < 0x1a) {
                              iVar22 = iVar22 * 0x24 + -0x57;
                            }
                            else {
                              if (0x19 < (ushort)(uVar3 - 0x41)) goto LAB_14006ca7c;
                              iVar22 = iVar22 * 0x24 + -0x37;
                            }
                            iVar22 = iVar22 + (uint)uVar3;
                          }
                          else {
                            iVar22 = (uint)*(ushort *)pppppppuVar20 + (iVar22 * 9 + -0xc) * 4;
                          }
LAB_14006ca7c:
                          pppppppuVar20 = (ushort *******)((longlong)pppppppuVar20 + 2);
                          uVar3 = *(ushort *)pppppppuVar20;
                        }
                        *(int *)(lVar19 + 0x98) = iVar22;
                        FUN_140002a40(&local_e8);
                      }
                      else if (iVar27 == 4) {
                        if (uVar23 == 0x31) {
                          *(undefined4 *)(lVar19 + 0x24) = 8;
                          *(undefined4 *)(lVar19 + 0x28) = 1;
                        }
                        else if (uVar23 == 0x32) {
                          *(undefined4 *)(lVar19 + 0x24) = 8;
                          *(undefined4 *)(lVar19 + 0x28) = 5;
                        }
                        else if (uVar23 == 0x33) {
                          *(undefined4 *)(lVar19 + 0x24) = 8;
                          *(undefined4 *)(lVar19 + 0x28) = 2;
                        }
                        local_c8 = (ushort *******)0x0;
                        uStack_c0 = 0;
                        local_b8 = 0;
                        local_b0 = 0;
                        if ((ulonglong)param_2[2] < 5) goto LAB_14006cd00;
                        puVar10 = param_2;
                        if (7 < (ulonglong)param_2[3]) {
                          puVar10 = (undefined8 *)*param_2;
                        }
                        FUN_140003b50(&local_c8,(longlong)puVar10 + 10,param_2[2] != 5);
                        pppppppuVar20 = (ushort *******)&local_c8;
                        if (7 < local_b0) {
                          pppppppuVar20 = local_c8;
                        }
                        iVar22 = 0;
                        uVar3 = *(ushort *)pppppppuVar20;
                        while (uVar3 != 0) {
                          if ((uVar3 < 0x30) || (0x39 < *(ushort *)pppppppuVar20)) {
                            uVar3 = *(ushort *)pppppppuVar20;
                            if ((ushort)(uVar3 - 0x61) < 0x1a) {
                              iVar22 = iVar22 * 0x24 + -0x57;
                            }
                            else {
                              if (0x19 < (ushort)(uVar3 - 0x41)) goto LAB_14006cb98;
                              iVar22 = iVar22 * 0x24 + -0x37;
                            }
                            iVar22 = iVar22 + (uint)uVar3;
                          }
                          else {
                            iVar22 = (uint)*(ushort *)pppppppuVar20 + (iVar22 * 9 + -0xc) * 4;
                          }
LAB_14006cb98:
                          pppppppuVar20 = (ushort *******)((longlong)pppppppuVar20 + 2);
                          uVar3 = *(ushort *)pppppppuVar20;
                        }
                        *(int *)(lVar19 + 0x98) = iVar22;
                        FUN_140002a40(&local_c8);
                        *(undefined4 *)(lVar19 + 0x40) = 0x50;
                      }
                      else if (iVar27 == 5) {
                        switch(uVar6 & 0xffff) {
                        case 0x31:
                          *(undefined4 *)(lVar19 + 0x24) = 7;
                          *(undefined4 *)(lVar19 + 0x2c) = 2;
                          break;
                        case 0x32:
                          *(undefined4 *)(lVar19 + 0x24) = 7;
                          *(undefined4 *)(lVar19 + 0x2c) = 3;
                          break;
                        case 0x33:
                          *(undefined4 *)(lVar19 + 0x24) = 7;
                          *(undefined4 *)(lVar19 + 0x2c) = 7;
                          break;
                        case 0x34:
                          *(undefined4 *)(lVar19 + 0x24) = 7;
                          *(undefined4 *)(lVar19 + 0x2c) = 8;
                          break;
                        case 0x35:
                          *(undefined4 *)(lVar19 + 0x24) = 7;
                          *(undefined4 *)(lVar19 + 0x2c) = 9;
                          break;
                        case 0x36:
                          *(undefined4 *)(lVar19 + 0x24) = 7;
                          *(undefined4 *)(lVar19 + 0x2c) = 10;
                        }
                      }
                    }
                    if (*(int *)(lVar19 + 0x24) != 0) {
                      if (*(int *)(lVar19 + 0x28) == 5) {
                        *(undefined4 *)(lVar19 + 0x94) = 10;
                      }
                      else {
                        uVar28 = 0;
                        if (*(int *)(lVar19 + 0x24) == 7) {
                          uVar28 = 5;
                        }
                        *(undefined4 *)(lVar19 + 0x94) = uVar28;
                      }
                      plVar21 = *(longlong **)(param_1 + 0x40);
                      if (plVar21 == *(longlong **)(param_1 + 0x48)) {
                        FUN_1400209b0(param_1 + 0x38,plVar21,&local_80);
                      }
                      else {
                        *plVar21 = 0;
                        plVar21[1] = 0;
                        if (plStack_78 != (longlong *)0x0) {
                          LOCK();
                          *(int *)(plStack_78 + 1) = (int)plStack_78[1] + 1;
                          UNLOCK();
                        }
                        *plVar21 = lVar19;
                        plVar21[1] = (longlong)plStack_78;
                        *(longlong *)(param_1 + 0x40) = *(longlong *)(param_1 + 0x40) + 0x10;
                      }
                    }
                    plVar21 = plStack_78;
                    if (plStack_78 != (longlong *)0x0) {
                      LOCK();
                      plVar15 = plStack_78 + 1;
                      lVar19 = *plVar15;
                      *(int *)plVar15 = (int)*plVar15 + -1;
                      UNLOCK();
                      if ((int)lVar19 == 1) {
                        (**(code **)*plStack_78)(plStack_78);
                        LOCK();
                        piVar1 = (int *)((longlong)plVar21 + 0xc);
                        iVar22 = *piVar1;
                        *piVar1 = *piVar1 + -1;
                        UNLOCK();
                        if (iVar22 == 1) {
                          (**(code **)(*plVar21 + 8))(plVar21);
                        }
                      }
                    }
                    iVar22 = local_178;
                  }
                }
                local_174 = local_174 + 1;
                if (iVar22 <= local_174) {
                  return 1;
                }
              }
            }
          }
                    /* WARNING: Subroutine does not return */
          FUN_140008620();
        }
        pwVar12 = L"MEASUREHS";
        lVar19 = 9;
        do {
          if (*(wchar_t *)((longlong)pwVar12 + (longlong)(puVar10 + -0x2806a3e1)) != *pwVar12)
          goto LAB_14006c156;
          pwVar12 = pwVar12 + 1;
          lVar19 = lVar19 + -1;
        } while (lVar19 != 0);
        plVar21 = param_2 + 4;
        if (7 < (ulonglong)param_2[7]) {
          plVar21 = (longlong *)*plVar21;
        }
        uVar7 = FUN_1402a8c84(plVar21);
        *(undefined4 *)(*(longlong *)(param_1 + 0x28) + 0x228) = uVar7;
      }
    }
  }
  return 1;
}


=== FUN_14006cee0 14006cee0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14006cee0(longlong param_1)

{
  int *piVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  longlong *plVar6;
  longlong lVar7;
  longlong lVar8;
  double dVar9;
  double dVar10;
  undefined8 *puVar11;
  longlong *plVar12;
  undefined8 *puVar13;
  undefined8 *puVar14;
  longlong *plVar15;
  longlong *plVar16;
  longlong *plVar17;
  int *piVar18;
  int iVar19;
  int *piVar20;
  double dVar21;
  double dVar22;
  double dVar23;
  undefined1 auStack_c8 [32];
  undefined1 local_a8;
  int *local_a0;
  undefined8 *local_98;
  undefined8 uStack_90;
  longlong *local_78;
  undefined8 local_70;
  longlong *local_68;
  longlong *plStack_60;
  ulonglong local_58;
  
  dVar10 = DAT_140398750;
  dVar9 = DAT_140398678;
  local_58 = DAT_1403f19c0 ^ (ulonglong)auStack_c8;
  piVar20 = *(int **)(param_1 + 0x60);
  local_a0 = *(int **)(param_1 + 0x68);
  if (piVar20 != local_a0) {
    plVar16 = (longlong *)(param_1 + 0x50);
    piVar18 = piVar20 + 3;
    do {
      plVar17 = (longlong *)0x0;
      puVar14 = (undefined8 *)*plVar16;
      if (*(char *)((longlong)puVar14[1] + 0x19) == '\0') {
        puVar13 = (undefined8 *)puVar14[1];
        do {
          if (*(int *)(puVar13 + 4) < *piVar18) {
            puVar11 = (undefined8 *)puVar13[2];
          }
          else {
            puVar11 = (undefined8 *)*puVar13;
            puVar14 = puVar13;
          }
          puVar13 = puVar11;
        } while (*(char *)((longlong)puVar11 + 0x19) == '\0');
      }
      if ((*(char *)((longlong)puVar14 + 0x19) == '\0') && (*(int *)(puVar14 + 4) <= *piVar18)) {
        plVar12 = (longlong *)FUN_1400f3188(0x40);
        if (plVar12 != (longlong *)0x0) {
          *plVar12 = 0;
          plVar12[1] = 0;
          *(undefined4 *)(plVar12 + 1) = 1;
          *(undefined4 *)((longlong)plVar12 + 0xc) = 1;
          *plVar12 = (longlong)std::_Ref_count_obj2<ChuniChartEventBPMChange>::vftable;
          plVar12[2] = 0;
          plVar12[3] = 0;
          plVar12[4] = 0;
          plVar12[5] = 0;
          plVar12[6] = 0;
          plVar12[7] = 0;
          *(undefined4 *)(plVar12 + 3) = 0;
          plVar12[4] = 0;
          plVar12[5] = 0;
          plVar12[2] = (longlong)ChuniChartEventBPMChange::vftable;
          *(undefined4 *)(plVar12 + 6) = 0;
          plVar12[7] = 0;
          plVar17 = plVar12;
        }
        iVar2 = *piVar20;
        plVar6 = *(longlong **)(*(longlong *)(param_1 + 0x28) + 0x378);
        plVar12 = *(longlong **)(*(longlong *)(param_1 + 0x28) + 0x370);
        dVar21 = dVar9;
        for (plVar15 = plVar12;
            (plVar15 != plVar6 && (lVar7 = *plVar15, *(int *)(lVar7 + 0x20) <= iVar2));
            plVar15 = plVar15 + 2) {
          dVar21 = (double)*(int *)(lVar7 + 0x24) / (double)*(int *)(lVar7 + 0x28);
        }
        iVar3 = piVar18[-2];
        iVar4 = piVar18[-1];
        dVar23 = 0.0;
        iVar19 = 0;
        if (0 < iVar2) {
          iVar19 = iVar2;
        }
        iVar2 = 0;
        dVar22 = dVar9;
        for (; plVar12 != plVar6; plVar12 = plVar12 + 2) {
          lVar7 = *plVar12;
          iVar5 = *(int *)(lVar7 + 0x20);
          if (iVar19 < iVar5) break;
          dVar23 = dVar23 + (double)((iVar5 - iVar2) * 0x780) * dVar22;
          dVar22 = (double)*(int *)(lVar7 + 0x24) / (double)*(int *)(lVar7 + 0x28);
          iVar2 = iVar5;
        }
        local_68 = plVar17 + 2;
        plStack_60 = plVar17;
        dVar23 = floor((double)((iVar19 - iVar2) * 0x780) * dVar22 + dVar23);
        *(int *)(plVar17 + 6) = (int)dVar23 + ((int)(dVar21 * dVar10) * iVar3) / iVar4;
        puVar14 = (undefined8 *)*plVar16;
        local_98 = (undefined8 *)puVar14[1];
        uStack_90 = uStack_90 & 0xffffffff00000000;
        if (*(char *)((longlong)local_98 + 0x19) == '\0') {
          puVar13 = local_98;
          do {
            local_98 = puVar13;
            if (*(int *)(local_98 + 4) < *piVar18) {
              uStack_90 = (ulonglong)uStack_90._4_4_ << 0x20;
              puVar13 = (undefined8 *)local_98[2];
            }
            else {
              uStack_90 = CONCAT44(uStack_90._4_4_,1);
              puVar13 = (undefined8 *)*local_98;
              puVar14 = local_98;
            }
          } while (*(char *)((longlong)puVar13 + 0x19) == '\0');
        }
        if ((*(char *)((longlong)puVar14 + 0x19) != '\0') || (*piVar18 < *(int *)(puVar14 + 4))) {
          if (*(longlong *)(param_1 + 0x58) == 0x555555555555555) {
                    /* WARNING: Subroutine does not return */
            FUN_140008790();
          }
          lVar7 = *plVar16;
          local_70 = 0;
          local_78 = plVar16;
          plVar12 = (longlong *)FUN_1400f3188(0x30);
          *(int *)(plVar12 + 4) = *piVar18;
          plVar12[5] = 0;
          *plVar12 = lVar7;
          plVar12[1] = lVar7;
          plVar12[2] = lVar7;
          *(undefined2 *)(plVar12 + 3) = 0;
          local_70 = 0;
          puVar14 = (undefined8 *)FUN_140007ce0(plVar16,&local_98);
        }
        plVar17[7] = puVar14[5];
        lVar7 = *(longlong *)(param_1 + 0x28);
        puVar14 = *(undefined8 **)(lVar7 + 0x360);
        if (puVar14 == *(undefined8 **)(lVar7 + 0x368)) {
          FUN_1400207a0(lVar7 + 0x358,puVar14,&local_68);
          plVar17 = plStack_60;
        }
        else {
          *puVar14 = 0;
          puVar14[1] = 0;
          if (plVar17 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar17 + 1) = (int)plVar17[1] + 1;
            UNLOCK();
          }
          *puVar14 = plVar17 + 2;
          puVar14[1] = plVar17;
          *(longlong *)(lVar7 + 0x360) = *(longlong *)(lVar7 + 0x360) + 0x10;
        }
        if (plVar17 != (longlong *)0x0) {
          LOCK();
          plVar12 = plVar17 + 1;
          lVar7 = *plVar12;
          *(int *)plVar12 = (int)*plVar12 + -1;
          UNLOCK();
          if ((int)lVar7 == 1) {
            (**(code **)*plVar17)(plVar17);
            LOCK();
            piVar1 = (int *)((longlong)plVar17 + 0xc);
            iVar2 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar2 == 1) {
              (**(code **)(*plVar17 + 8))(plVar17);
            }
          }
        }
      }
      piVar20 = piVar20 + 4;
      piVar18 = piVar18 + 4;
    } while (piVar20 != local_a0);
  }
  for (plVar16 = *(longlong **)(*(longlong *)(param_1 + 0x28) + 0x358);
      plVar16 != *(longlong **)(*(longlong *)(param_1 + 0x28) + 0x360); plVar16 = plVar16 + 2) {
    if (*(int *)(*plVar16 + 0x20) == 0) goto LAB_14006d379;
  }
  plStack_60 = (longlong *)FUN_1400f3188(0x40);
  if (plStack_60 == (longlong *)0x0) {
    plStack_60 = (longlong *)0x0;
  }
  else {
    *plStack_60 = 0;
    plStack_60[1] = 0;
    *(undefined4 *)(plStack_60 + 1) = 1;
    *(undefined4 *)((longlong)plStack_60 + 0xc) = 1;
    *plStack_60 = (longlong)std::_Ref_count_obj2<ChuniChartEventBPMChange>::vftable;
    plStack_60[2] = 0;
    plStack_60[3] = 0;
    plStack_60[4] = 0;
    plStack_60[5] = 0;
    plStack_60[6] = 0;
    plStack_60[7] = 0;
    *(undefined4 *)(plStack_60 + 3) = 0;
    plStack_60[4] = 0;
    plStack_60[5] = 0;
    plStack_60[2] = (longlong)ChuniChartEventBPMChange::vftable;
    *(undefined4 *)(plStack_60 + 6) = 0;
    plStack_60[7] = 0;
  }
  local_68 = plStack_60 + 2;
  *(undefined4 *)(plStack_60 + 6) = 0;
  plStack_60[7] = 0x405e000000000000;
  lVar7 = *(longlong *)(param_1 + 0x28);
  puVar14 = *(undefined8 **)(lVar7 + 0x360);
  if (puVar14 == *(undefined8 **)(lVar7 + 0x368)) {
    FUN_1400207a0(lVar7 + 0x358,puVar14,&local_68);
  }
  else {
    *puVar14 = 0;
    puVar14[1] = 0;
    if (plStack_60 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_60 + 1) = (int)plStack_60[1] + 1;
      UNLOCK();
    }
    *puVar14 = local_68;
    puVar14[1] = plStack_60;
    *(longlong *)(lVar7 + 0x360) = *(longlong *)(lVar7 + 0x360) + 0x10;
  }
  plVar16 = plStack_60;
  if (plStack_60 != (longlong *)0x0) {
    LOCK();
    plVar17 = plStack_60 + 1;
    lVar7 = *plVar17;
    *(int *)plVar17 = (int)*plVar17 + -1;
    UNLOCK();
    if ((int)lVar7 == 1) {
      (**(code **)*plStack_60)(plStack_60);
      LOCK();
      piVar20 = (int *)((longlong)plVar16 + 0xc);
      iVar2 = *piVar20;
      *piVar20 = *piVar20 + -1;
      UNLOCK();
      if (iVar2 == 1) {
        (**(code **)(*plVar16 + 8))(plVar16);
      }
    }
  }
LAB_14006d379:
  lVar7 = *(longlong *)(*(longlong *)(param_1 + 0x28) + 0x360);
  lVar8 = *(longlong *)(*(longlong *)(param_1 + 0x28) + 0x358);
  FUN_14006ee50(lVar8,lVar7,lVar7 - lVar8 >> 4,local_a8);
  return;
}


=== FUN_14006d3e0 14006d3e0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14006d3e0(longlong param_1)

{
  longlong *plVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  undefined4 *puVar5;
  int *piVar6;
  longlong lVar7;
  undefined8 *puVar8;
  longlong lVar9;
  int iVar10;
  double dVar11;
  longlong *plVar12;
  undefined4 *puVar13;
  longlong *plVar14;
  int iVar15;
  double dVar16;
  double dVar17;
  undefined1 auStack_78 [32];
  undefined1 local_58;
  longlong *local_50;
  longlong *plStack_48;
  ulonglong local_40;
  
  dVar11 = DAT_140398678;
  local_40 = DAT_1403f19c0 ^ (ulonglong)auStack_78;
  puVar13 = *(undefined4 **)(param_1 + 0x78);
  puVar5 = *(undefined4 **)(param_1 + 0x80);
  plVar1 = (longlong *)(param_1 + 0x28);
  do {
    if (puVar13 == puVar5) {
      lVar7 = *(longlong *)(*plVar1 + 0x348);
      lVar9 = *(longlong *)(*plVar1 + 0x340);
      FUN_14006ee50(lVar9,lVar7,lVar7 - lVar9 >> 4,local_58);
      return;
    }
    plVar12 = (longlong *)FUN_1400f3188(0x40);
    if (plVar12 == (longlong *)0x0) {
      plVar12 = (longlong *)0x0;
    }
    else {
      *plVar12 = 0;
      plVar12[1] = 0;
      *(undefined4 *)(plVar12 + 1) = 1;
      *(undefined4 *)((longlong)plVar12 + 0xc) = 1;
      *plVar12 = (longlong)std::_Ref_count_obj2<ChuniChartEventTimeline>::vftable;
      plVar12[2] = 0;
      plVar12[3] = 0;
      plVar12[4] = 0;
      plVar12[5] = 0;
      plVar12[6] = 0;
      plVar12[7] = 0;
      *(undefined4 *)(plVar12 + 3) = 0;
      plVar12[4] = 0;
      plVar12[5] = 0;
      plVar12[2] = (longlong)ChuniChartEventTimeline::vftable;
      plVar12[6] = 0;
      plVar12[7] = 0;
    }
    *(undefined4 *)((longlong)plVar12 + 0x34) = *puVar13;
    piVar6 = (int *)*plVar1;
    iVar2 = puVar13[2];
    iVar3 = *piVar6;
    dVar17 = 0.0;
    iVar15 = 0;
    if (0 < (int)puVar13[1]) {
      iVar15 = puVar13[1];
    }
    iVar10 = 0;
    dVar16 = dVar11;
    for (plVar14 = *(longlong **)(piVar6 + 0xdc); plVar14 != *(longlong **)(piVar6 + 0xde);
        plVar14 = plVar14 + 2) {
      lVar7 = *plVar14;
      iVar4 = *(int *)(lVar7 + 0x20);
      if (iVar15 < iVar4) break;
      dVar17 = dVar17 + (double)((iVar4 - iVar10) * 0x780) * dVar16;
      dVar16 = (double)*(int *)(lVar7 + 0x24) / (double)*(int *)(lVar7 + 0x28);
      iVar10 = iVar4;
    }
    local_50 = plVar12 + 2;
    plStack_48 = plVar12;
    dVar17 = floor((double)((iVar15 - iVar10) * 0x780) * dVar16 + dVar17);
    *(int *)(plVar12 + 6) = (int)dVar17 + (iVar2 * 0x780) / iVar3;
    plVar12[7] = *(longlong *)(puVar13 + 4);
    lVar7 = *plVar1;
    puVar8 = *(undefined8 **)(lVar7 + 0x348);
    if (puVar8 == *(undefined8 **)(lVar7 + 0x350)) {
      FUN_1400207a0(lVar7 + 0x340,puVar8,&local_50);
      plVar12 = plStack_48;
    }
    else {
      *puVar8 = 0;
      puVar8[1] = 0;
      if (plVar12 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar12 + 1) = (int)plVar12[1] + 1;
        UNLOCK();
      }
      *puVar8 = plVar12 + 2;
      puVar8[1] = plVar12;
      *(longlong *)(lVar7 + 0x348) = *(longlong *)(lVar7 + 0x348) + 0x10;
    }
    if (plVar12 != (longlong *)0x0) {
      LOCK();
      plVar14 = plVar12 + 1;
      lVar7 = *plVar14;
      *(int *)plVar14 = (int)*plVar14 + -1;
      UNLOCK();
      if ((int)lVar7 == 1) {
        (**(code **)*plVar12)(plVar12);
        LOCK();
        piVar6 = (int *)((longlong)plVar12 + 0xc);
        iVar2 = *piVar6;
        *piVar6 = *piVar6 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          (**(code **)(*plVar12 + 8))(plVar12);
        }
      }
    }
    puVar13 = puVar13 + 6;
  } while( true );
}


=== FUN_14006d650 14006d650

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14006d650(longlong param_1)

{
  int *piVar1;
  char cVar2;
  uint uVar3;
  int iVar4;
  longlong *plVar5;
  longlong lVar6;
  longlong *plVar7;
  undefined8 *puVar8;
  undefined8 *puVar9;
  undefined8 *puVar10;
  undefined8 *puVar11;
  longlong *plVar12;
  longlong *plVar13;
  undefined8 **ppuVar14;
  undefined1 auStack_a8 [32];
  undefined1 local_88 [16];
  undefined8 *local_78 [6];
  longlong local_48;
  longlong *plStack_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_a8;
  local_78[4] = (undefined8 *)0x0;
  local_78[5] = (undefined8 *)0x0;
  local_78[4] = (undefined8 *)FUN_1400f3188(0x38);
  *local_78[4] = local_78[4];
  local_78[4][1] = local_78[4];
  local_78[4][2] = local_78[4];
  *(undefined2 *)(local_78[4] + 3) = 0x101;
  local_78[2] = (undefined8 *)0x0;
  local_78[3] = (undefined8 *)0x0;
  local_78[2] = (undefined8 *)FUN_1400f3188(0x38);
  *local_78[2] = local_78[2];
  local_78[2][1] = local_78[2];
  local_78[2][2] = local_78[2];
  *(undefined2 *)(local_78[2] + 3) = 0x101;
  local_78[0] = (undefined8 *)0x0;
  local_78[1] = (undefined8 *)0x0;
  local_78[0] = (undefined8 *)FUN_1400f3188(0x38);
  *local_78[0] = local_78[0];
  local_78[0][1] = local_78[0];
  local_78[0][2] = local_78[0];
  *(undefined2 *)(local_78[0] + 3) = 0x101;
  plVar13 = *(longlong **)(param_1 + 0x38);
  plVar5 = *(longlong **)(param_1 + 0x40);
  do {
    if (plVar13 == plVar5) {
      FUN_14006ed30(local_78,local_78,local_78[0][1]);
      FUN_140004c40(local_78[0],0x38);
      FUN_14006ed30(local_78 + 2,local_78 + 2,local_78[2][1]);
      FUN_140004c40(local_78[2],0x38);
      FUN_14006ed30(local_78 + 4,local_78 + 4,local_78[4][1]);
      FUN_140004c40(local_78[4],0x38);
      return;
    }
    lVar6 = *plVar13;
    uVar3 = *(uint *)(lVar6 + 0x24);
    if ((uVar3 < 0xd) && ((0x1760U >> (uVar3 & 0x1f) & 1) != 0)) {
      local_48 = 0;
      plStack_40 = (longlong *)0x0;
      if (uVar3 == 6) {
        ppuVar14 = local_78 + 4;
        puVar11 = local_78[4];
      }
      else if (uVar3 == 5) {
        ppuVar14 = local_78 + 2;
        puVar11 = local_78[2];
      }
      else {
        if (uVar3 != 8) goto LAB_14006d98d;
        ppuVar14 = local_78;
        puVar11 = local_78[0];
      }
      piVar1 = (int *)(lVar6 + 0x98);
      if (*(int *)(lVar6 + 0x28) == 1) {
        FUN_14006f390(ppuVar14,local_88,piVar1,plVar13);
LAB_14006d953:
        plVar12 = plStack_40;
      }
      else {
        if (*(char *)((longlong)puVar11[1] + 0x19) == '\0') {
          puVar8 = (undefined8 *)puVar11[1];
          do {
            if (*(int *)(puVar8 + 4) < *piVar1) {
              puVar9 = (undefined8 *)puVar8[2];
            }
            else {
              puVar9 = (undefined8 *)*puVar8;
              puVar11 = puVar8;
            }
            puVar8 = puVar9;
          } while (*(char *)((longlong)puVar9 + 0x19) == '\0');
        }
        if ((*(char *)((longlong)puVar11 + 0x19) != '\0') ||
           (iVar4 = *piVar1, iVar4 < *(int *)(puVar11 + 4))) goto LAB_14006d953;
        puVar11 = (undefined8 *)(*ppuVar14)[1];
        cVar2 = *(char *)((longlong)puVar11 + 0x19);
        puVar8 = *ppuVar14;
        while (cVar2 == '\0') {
          if (*(int *)(puVar11 + 4) < iVar4) {
            puVar9 = (undefined8 *)puVar11[2];
            puVar11 = puVar8;
          }
          else {
            puVar9 = (undefined8 *)*puVar11;
          }
          puVar8 = puVar11;
          puVar11 = puVar9;
          cVar2 = *(char *)((longlong)puVar9 + 0x19);
        }
        if ((*(char *)((longlong)puVar8 + 0x19) != '\0') || (iVar4 < *(int *)(puVar8 + 4))) {
                    /* WARNING: Subroutine does not return */
          FUN_1400f0d5c("invalid map<K, T> key");
        }
        if (puVar8[6] != 0) {
          LOCK();
          piVar1 = (int *)(puVar8[6] + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        lVar6 = puVar8[5];
        plVar12 = (longlong *)puVar8[6];
        plVar7 = *(longlong **)(lVar6 + 0xa8);
        local_48 = lVar6;
        plStack_40 = plVar12;
        if ((((longlong)plVar7 - *(longlong *)(lVar6 + 0xa0) & 0xfffffffffffffff0U) == 0) ||
           (*(int *)(plVar7[-2] + 0x4c) != *(int *)(*plVar13 + 0x4c))) {
          if (plVar7 == *(longlong **)(lVar6 + 0xb0)) {
            FUN_1400209b0((longlong *)(lVar6 + 0xa0),plVar7,plVar13);
          }
          else {
            *plVar7 = 0;
            plVar7[1] = 0;
            if (plVar13[1] != 0) {
              LOCK();
              piVar1 = (int *)(plVar13[1] + 8);
              *piVar1 = *piVar1 + 1;
              UNLOCK();
            }
            *plVar7 = *plVar13;
            plVar7[1] = plVar13[1];
            *(longlong *)(lVar6 + 0xa8) = *(longlong *)(lVar6 + 0xa8) + 0x10;
          }
        }
        if ((*(int *)(lVar6 + 0x24) == 5) || (*(int *)(lVar6 + 0x24) == 8)) {
          *(undefined4 *)(*plVar13 + 0x38) = *(undefined4 *)(lVar6 + 0x38);
          *(undefined4 *)(*plVar13 + 0x3c) = *(undefined4 *)(lVar6 + 0x3c);
        }
        lVar6 = *plVar13;
        if (*(int *)(lVar6 + 0x28) - 5U < 2) {
          puVar11 = *ppuVar14;
          puVar8 = puVar11;
          if (*(char *)((longlong)puVar11[1] + 0x19) == '\0') {
            puVar9 = (undefined8 *)puVar11[1];
            do {
              if (*(int *)(puVar9 + 4) < *(int *)(lVar6 + 0x98)) {
                puVar10 = (undefined8 *)puVar9[2];
              }
              else {
                if ((*(char *)((longlong)puVar11 + 0x19) != '\0') &&
                   (*(int *)(lVar6 + 0x98) < *(int *)(puVar9 + 4))) {
                  puVar11 = puVar9;
                }
                puVar10 = (undefined8 *)*puVar9;
                puVar8 = puVar9;
              }
              puVar9 = puVar10;
            } while (*(char *)((longlong)puVar10 + 0x19) == '\0');
          }
          if (*(char *)((longlong)puVar11 + 0x19) == '\0') {
            puVar9 = puVar11;
          }
          else {
            puVar9 = *ppuVar14 + 1;
          }
          if (*(char *)((longlong)*puVar9 + 0x19) == '\0') {
            puVar9 = (undefined8 *)*puVar9;
            do {
              if (*(int *)(lVar6 + 0x98) < *(int *)(puVar9 + 4)) {
                puVar10 = (undefined8 *)*puVar9;
                puVar11 = puVar9;
              }
              else {
                puVar10 = (undefined8 *)puVar9[2];
              }
              puVar9 = puVar10;
            } while (*(char *)((longlong)puVar10 + 0x19) == '\0');
          }
          FUN_14006e850(ppuVar14,puVar8,puVar11);
        }
      }
      if (plVar12 != (longlong *)0x0) {
        LOCK();
        plVar7 = plVar12 + 1;
        lVar6 = *plVar7;
        *(int *)plVar7 = (int)*plVar7 + -1;
        UNLOCK();
        if ((int)lVar6 == 1) {
          (**(code **)*plVar12)(plVar12);
          LOCK();
          piVar1 = (int *)((longlong)plVar12 + 0xc);
          iVar4 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar4 == 1) {
            (**(code **)(*plVar12 + 8))(plVar12);
          }
        }
      }
    }
LAB_14006d98d:
    plVar13 = plVar13 + 2;
  } while( true );
}


=== FUN_14006da70 14006da70

void FUN_14006da70(longlong param_1)

{
  int *piVar1;
  longlong *plVar2;
  longlong lVar3;
  longlong lVar4;
  longlong *plVar5;
  longlong *plVar6;
  longlong *plVar7;
  longlong *plVar8;
  
  plVar2 = *(longlong **)(param_1 + 0x40);
  for (plVar7 = *(longlong **)(param_1 + 0x38); plVar7 != plVar2; plVar7 = plVar7 + 2) {
    lVar3 = *plVar7;
    if (*(int *)(lVar3 + 0x24) == 7) {
      plVar8 = *(longlong **)(param_1 + 0x38);
      if (plVar8 != *(longlong **)(param_1 + 0x40)) {
        do {
          lVar4 = *plVar8;
          if ((((*(int *)(lVar3 + 0x4c) == *(int *)(lVar4 + 0x4c)) &&
               (*(int *)(lVar3 + 0x38) == *(int *)(lVar4 + 0x38))) &&
              (*(int *)(lVar3 + 0x3c) == *(int *)(lVar4 + 0x3c))) &&
             ((*(int *)(lVar4 + 0x24) - 1U < 4 ||
              ((*(int *)(lVar4 + 0x24) - 5U < 2 && (*(int *)(lVar4 + 0x28) - 5U < 2)))))) {
            plVar6 = *(longlong **)(lVar4 + 0xa0);
            while( true ) {
              if (plVar6 == *(longlong **)(lVar4 + 0xa8)) {
                plVar8 = *(longlong **)(lVar4 + 0xa8);
                if (plVar8 == *(longlong **)(lVar4 + 0xb0)) {
                  FUN_1400209b0((undefined8 *)(lVar4 + 0xa0),plVar8,plVar7);
                }
                else {
                  *plVar8 = 0;
                  plVar8[1] = 0;
                  if (plVar7[1] != 0) {
                    LOCK();
                    piVar1 = (int *)(plVar7[1] + 8);
                    *piVar1 = *piVar1 + 1;
                    UNLOCK();
                  }
                  *plVar8 = *plVar7;
                  plVar8[1] = plVar7[1];
                  *(longlong *)(lVar4 + 0xa8) = *(longlong *)(lVar4 + 0xa8) + 0x10;
                }
                goto LAB_14006db7f;
              }
              if (*(int *)(*plVar6 + 0x24) == 7) break;
              plVar6 = plVar6 + 2;
            }
          }
          plVar8 = plVar8 + 2;
        } while (plVar8 != *(longlong **)(param_1 + 0x40));
      }
    }
LAB_14006db7f:
  }
  plVar2 = *(longlong **)(param_1 + 0x40);
  plVar7 = *(longlong **)(param_1 + 0x38);
  do {
    if (plVar7 == plVar2) {
      return;
    }
    lVar3 = *plVar7;
    if ((*(int *)(lVar3 + 0x24) == 8) && (*(int *)(lVar3 + 0x28) == 1)) {
      plVar8 = *(longlong **)(param_1 + 0x38);
      if (plVar8 != *(longlong **)(param_1 + 0x40)) {
        do {
          lVar4 = *plVar8;
          if ((((*(int *)(lVar3 + 0x4c) == *(int *)(lVar4 + 0x4c)) &&
               (*(int *)(lVar3 + 0x38) == *(int *)(lVar4 + 0x38))) &&
              (*(int *)(lVar3 + 0x3c) == *(int *)(lVar4 + 0x3c))) &&
             ((*(int *)(lVar4 + 0x24) == 7 && (*(int *)(lVar4 + 0x2c) == 2)))) {
            plVar6 = *(longlong **)(lVar4 + 0xa8);
            plVar5 = *(longlong **)(lVar4 + 0xa0);
            if (plVar5 != plVar6) {
              do {
                if ((*(int *)(*plVar5 + 0x24) == 8) && (*(int *)(*plVar5 + 0x28) == 1)) break;
                plVar5 = plVar5 + 2;
              } while (plVar5 != plVar6);
              if (plVar5 != plVar6) goto LAB_14006dc2d;
            }
            plVar8 = *(longlong **)(lVar4 + 0xa8);
            if (plVar8 == *(longlong **)(lVar4 + 0xb0)) {
              FUN_1400209b0((longlong *)(lVar4 + 0xa0),plVar8,plVar7);
            }
            else {
              *plVar8 = 0;
              plVar8[1] = 0;
              if (plVar7[1] != 0) {
                LOCK();
                piVar1 = (int *)(plVar7[1] + 8);
                *piVar1 = *piVar1 + 1;
                UNLOCK();
              }
              *plVar8 = *plVar7;
              plVar8[1] = plVar7[1];
              *(longlong *)(lVar4 + 0xa8) = *(longlong *)(lVar4 + 0xa8) + 0x10;
            }
            break;
          }
LAB_14006dc2d:
          plVar8 = plVar8 + 2;
        } while (plVar8 != *(longlong **)(param_1 + 0x40));
      }
    }
    plVar7 = plVar7 + 2;
  } while( true );
}


=== FUN_14006dca0 14006dca0

void FUN_14006dca0(longlong param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  undefined8 *puVar6;
  longlong *plVar7;
  undefined8 *puVar8;
  longlong *plVar9;
  undefined1 local_28 [8];
  longlong *local_20;
  
  plVar9 = *(longlong **)(param_1 + 0x38);
  plVar4 = *(longlong **)(param_1 + 0x40);
  do {
    if (plVar9 == plVar4) {
      return;
    }
    lVar5 = *plVar9;
    iVar3 = *(int *)(lVar5 + 0x24);
    if ((((iVar3 == 1) || (iVar3 == 2)) || (iVar3 == 3)) || (iVar3 == 4)) {
LAB_14006dd22:
      if (((0xc < *(uint *)(lVar5 + 0x24)) ||
          ((0x1760U >> (*(uint *)(lVar5 + 0x24) & 0x1f) & 1) == 0)) ||
         ((*(longlong *)(lVar5 + 0xa0) != *(longlong *)(lVar5 + 0xa8) &&
          (*(int *)(*(longlong *)(*(longlong *)(lVar5 + 0xa8) + -0x10) + 0x28) - 5U < 2)))) {
        lVar5 = *(longlong *)(param_1 + 0x28);
        puVar8 = (undefined8 *)FUN_14006e0a0(local_28,plVar9);
        puVar6 = *(undefined8 **)(lVar5 + 0x330);
        if (puVar6 == *(undefined8 **)(lVar5 + 0x338)) {
          FUN_140075fc0(lVar5 + 0x328);
        }
        else {
          *puVar6 = 0;
          puVar6[1] = 0;
          *puVar6 = *puVar8;
          puVar6[1] = puVar8[1];
          *puVar8 = 0;
          puVar8[1] = 0;
          *(longlong *)(lVar5 + 0x330) = *(longlong *)(lVar5 + 0x330) + 0x10;
        }
        plVar7 = local_20;
        if (local_20 != (longlong *)0x0) {
          LOCK();
          plVar1 = local_20 + 1;
          lVar5 = *plVar1;
          *(int *)plVar1 = (int)*plVar1 + -1;
          UNLOCK();
          if ((int)lVar5 == 1) {
            (**(code **)*local_20)(local_20);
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
      }
    }
    else {
      if (iVar3 == 5) {
        if (*(int *)(lVar5 + 0x28) != 1) goto LAB_14006dd0c;
        goto LAB_14006dd22;
      }
      if (iVar3 == 6) {
        iVar3 = *(int *)(lVar5 + 0x28);
joined_r0x00014006dd1c:
        if (iVar3 == 1) goto LAB_14006dd22;
      }
      else {
LAB_14006dd0c:
        if (iVar3 == 10) {
          iVar3 = *(int *)(lVar5 + 0x28);
          goto joined_r0x00014006dd1c;
        }
      }
    }
    plVar9 = plVar9 + 2;
  } while( true );
}


