=== BEGIN @ FUN_14005cf00 14005cf00

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Removing unreachable block (ram,0x00014005cfcf) */
/* WARNING: Type propagation algorithm not settling */

undefined8 FUN_14005cf00(longlong param_1,longlong *param_2,char param_3)

{
  longlong *plVar1;
  int *piVar2;
  byte bVar3;
  int iVar4;
  short sVar5;
  int iVar6;
  undefined4 uVar7;
  ushort *puVar8;
  undefined8 *******pppppppuVar9;
  longlong *plVar10;
  wchar_t *pwVar11;
  short *psVar12;
  longlong lVar13;
  undefined8 *puVar14;
  int iVar15;
  undefined8 *puVar16;
  undefined8 uVar17;
  undefined1 auStack_2f8 [32];
  char local_2d8;
  undefined8 *******local_2d0;
  undefined8 uStack_2c8;
  longlong local_2c0;
  ulonglong local_2b8;
  longlong *local_2a8;
  undefined8 *local_2a0;
  undefined8 *puStack_298;
  undefined8 *local_290;
  undefined8 *******local_288;
  undefined8 uStack_280;
  longlong local_278;
  ulonglong local_270;
  undefined8 local_268;
  undefined8 uStack_260;
  undefined8 local_258;
  undefined8 local_250;
  longlong local_248 [9];
  longlong alStack_200 [23];
  undefined1 local_148 [256];
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_2f8;
  iVar6 = 0;
  local_2d8 = param_3;
  local_2a8 = param_2;
  if (*param_2 == 0) {
    plVar10 = (longlong *)param_2[1];
  }
  else {
    local_2d0 = (undefined8 *******)0x0;
    uStack_2c8 = 0;
    local_2c0 = 0;
    local_2b8 = 0;
    uVar17 = 5;
    if (*(ulonglong *)(param_1 + 0x20) < 5) {
      uVar17 = *(undefined8 *)(param_1 + 0x20);
    }
    lVar13 = param_1 + 0x10;
    if (7 < *(ulonglong *)(param_1 + 0x28)) {
      lVar13 = *(longlong *)(param_1 + 0x10);
    }
    FUN_140003b50(&local_2d0,lVar13,uVar17);
    pppppppuVar9 = &local_2d0;
    if (7 < local_2b8) {
      pppppppuVar9 = local_2d0;
    }
    if (local_2c0 == 5) {
      puVar8 = &DAT_1403512d8;
      lVar13 = 5;
      do {
        if (*(ushort *)((longlong)puVar8 + (longlong)(pppppppuVar9 + -0x2806a25b)) != *puVar8) {
          iVar6 = 1;
          if (*(ushort *)((longlong)puVar8 + (longlong)(pppppppuVar9 + -0x2806a25b)) < *puVar8) {
            iVar6 = -1;
          }
          break;
        }
        puVar8 = puVar8 + 1;
        lVar13 = lVar13 + -1;
      } while (lVar13 != 0);
      FUN_140002a40(&local_2d0);
      if (iVar6 == 0) {
        FUN_140007970(param_1 + 0x30,param_2);
        puVar14 = *(undefined8 **)(param_1 + 0x48);
        puVar16 = *(undefined8 **)(param_1 + 0x50);
        if (puVar14 != puVar16) {
          do {
            FUN_1400206a0(puVar14);
            puVar14 = puVar14 + 2;
          } while (puVar14 != puVar16);
          puVar16 = *(undefined8 **)(param_1 + 0x48);
          *(undefined8 **)(param_1 + 0x50) = puVar16;
        }
        if (puVar16 == *(undefined8 **)(param_1 + 0x58)) {
          FUN_1400606e0(param_1 + 0x48,puVar16);
        }
        else {
          *puVar16 = 0;
          puVar16[1] = 0;
          *(longlong *)(param_1 + 0x50) = *(longlong *)(param_1 + 0x50) + 0x10;
        }
        iVar15 = 0;
        *(undefined4 *)(param_1 + 0x40) = 0;
        FUN_1402d2e00(local_248,0,0xf8);
        FUN_140056be0(local_248,param_1 + 0x10);
        uStack_280 = 0;
        local_270 = 7;
        local_288 = (undefined8 *******)0x0;
        local_2a0 = (undefined8 *)0x0;
        puStack_298 = (undefined8 *)0x0;
        local_290 = (undefined8 *)0x0;
        iVar6 = 0;
LAB_14005d0d0:
        local_278 = 0;
        pppppppuVar9 = &local_288;
        if (7 < local_270) {
          pppppppuVar9 = local_288;
        }
        *(undefined2 *)pppppppuVar9 = 0;
        do {
          plVar10 = *(longlong **)((longlong)alStack_200 + (longlong)*(int *)(local_248[0] + 4));
          if (*(longlong *)plVar10[7] == 0) {
LAB_14005d128:
            sVar5 = (**(code **)(*plVar10 + 0x38))();
          }
          else {
            iVar4 = *(int *)plVar10[10];
            if (iVar4 < 1) goto LAB_14005d128;
            *(int *)plVar10[10] = iVar4 + -1;
            psVar12 = *(short **)plVar10[7];
            *(short **)plVar10[7] = psVar12 + 1;
            sVar5 = *psVar12;
          }
          if (((sVar5 == -1) || (sVar5 == 10)) || (sVar5 == 0xd)) goto LAB_14005d14e;
          FUN_1400027d0(&local_288,sVar5);
        } while( true );
      }
    }
    else {
      FUN_140002a40(&local_2d0);
    }
LAB_14005d602:
    plVar10 = (longlong *)param_2[1];
  }
  if (plVar10 != (longlong *)0x0) {
    LOCK();
    plVar1 = plVar10 + 1;
    lVar13 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar13 == 1) {
      (**(code **)*plVar10)(plVar10);
      LOCK();
      piVar2 = (int *)((longlong)plVar10 + 0xc);
      iVar6 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar6 == 1) {
        (**(code **)(*plVar10 + 8))(plVar10);
      }
    }
  }
  return 0;
LAB_14005d14e:
  if (local_278 == 0) {
    if (sVar5 == -1) {
      FUN_14004a460(*(undefined8 *)(param_1 + 0x30));
      FUN_14004aa40(*(longlong *)(param_1 + 0x30),*(longlong *)(param_1 + 0x30) + 0x328);
      FUN_140048ee0(*(undefined8 *)(param_1 + 0x30));
      FUN_1400489b0(*(undefined8 *)(param_1 + 0x30));
      (*(code *)**(undefined8 **)(*(longlong *)(param_1 + 0x30) + 0x3d0))();
      FUN_14002b460(&local_2a0);
      FUN_140002a40(&local_288);
      FUN_140043bf0(local_248);
      plVar10 = (longlong *)param_2[1];
      if (plVar10 != (longlong *)0x0) {
        LOCK();
        plVar1 = plVar10 + 1;
        lVar13 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar13 == 1) {
          (**(code **)*plVar10)(plVar10);
          LOCK();
          piVar2 = (int *)((longlong)plVar10 + 0xc);
          iVar6 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plVar10 + 8))(plVar10);
          }
        }
      }
      return 1;
    }
  }
  else {
    pppppppuVar9 = &local_288;
    if (7 < local_270) {
      pppppppuVar9 = local_288;
    }
    lVar13 = local_278 + -1;
    if (*(short *)((longlong)pppppppuVar9 + lVar13 * 2) == 0xd) {
      pppppppuVar9 = &local_288;
      if (7 < local_270) {
        pppppppuVar9 = local_288;
      }
      local_278 = lVar13;
      *(undefined2 *)((longlong)pppppppuVar9 + lVar13 * 2) = 0;
    }
    if (local_278 != 0) {
      FUN_1402d2e00(local_148,0,0xf8);
      FUN_140056be0(local_148,&local_288);
      puVar14 = puStack_298;
      uStack_260 = 0;
      local_258 = 0;
      local_250 = 7;
      local_268 = 0;
      puVar16 = local_2a0;
      if (local_2a0 != puStack_298) {
        do {
          FUN_140002a40(puVar16);
          puVar16 = puVar16 + 4;
        } while (puVar16 != puVar14);
        puStack_298 = local_2a0;
      }
      plVar10 = (longlong *)FUN_140059dd0(local_148,&local_268,9);
      bVar3 = *(byte *)((longlong)*(int *)(*plVar10 + 4) + 0x10 + (longlong)plVar10);
      while ((bVar3 & 6) == 0) {
        if (puStack_298 == local_290) {
          FUN_14003e8b0(&local_2a0,puStack_298,&local_268);
        }
        else {
          FUN_1400034a0(puStack_298,&local_268);
          puStack_298 = puStack_298 + 4;
        }
        plVar10 = (longlong *)FUN_140059dd0(local_148,&local_268,9);
        bVar3 = *(byte *)((longlong)*(int *)(*plVar10 + 4) + 0x10 + (longlong)plVar10);
      }
      FUN_140002a40(&local_268);
      FUN_140043bf0(local_148);
      puVar14 = local_2a0;
      if (7 < (ulonglong)local_2a0[3]) {
        puVar14 = (undefined8 *)*local_2a0;
      }
      if (local_2a0[2] == 5) {
        pwVar11 = L"BEGIN";
        lVar13 = 5;
        do {
          if (*(wchar_t *)((longlong)pwVar11 + (longlong)(puVar14 + -0x2806a28c)) != *pwVar11)
          goto LAB_14005d3f3;
          pwVar11 = pwVar11 + 1;
          lVar13 = lVar13 + -1;
        } while (lVar13 != 0);
        if (1 < (ulonglong)((longlong)puStack_298 - (longlong)local_2a0 >> 5)) {
          puVar14 = local_2a0 + 4;
          puVar16 = puVar14;
          if (7 < (ulonglong)local_2a0[7]) {
            puVar16 = (undefined8 *)*puVar14;
          }
          if (local_2a0[6] == 4) {
            psVar12 = &DAT_140351470;
            lVar13 = 4;
            do {
              if (*(short *)((longlong)psVar12 + (longlong)(puVar16 + -0x2806a28e)) != *psVar12)
              goto LAB_14005d360;
              psVar12 = psVar12 + 1;
              lVar13 = lVar13 + -1;
            } while (lVar13 != 0);
            iVar15 = 1;
          }
          else {
LAB_14005d360:
            if (7 < (ulonglong)local_2a0[7]) {
              puVar14 = (undefined8 *)*puVar14;
            }
            if (local_2a0[6] == 6) {
              pwVar11 = L"HEADER";
              lVar13 = 6;
              do {
                if (*(wchar_t *)((longlong)pwVar11 + (longlong)(puVar14 + -0x2806a290)) != *pwVar11)
                goto LAB_14005d3a0;
                pwVar11 = pwVar11 + 1;
                lVar13 = lVar13 + -1;
              } while (lVar13 != 0);
              iVar15 = 2;
            }
            else {
LAB_14005d3a0:
              puVar14 = local_2a0 + 4;
              if (7 < (ulonglong)local_2a0[7]) {
                puVar14 = (undefined8 *)*puVar14;
              }
              if (local_2a0[6] == 5) {
                pwVar11 = L"NOTES";
                lVar13 = 5;
                do {
                  if (*(wchar_t *)((longlong)pwVar11 + (longlong)(puVar14 + -0x2806a292)) !=
                      *pwVar11) goto LAB_14005d0d0;
                  pwVar11 = pwVar11 + 1;
                  lVar13 = lVar13 + -1;
                } while (lVar13 != 0);
                iVar15 = 3;
              }
            }
          }
        }
      }
      else {
LAB_14005d3f3:
        if (iVar15 == 0) {
          if (1 < (ulonglong)((longlong)puStack_298 - (longlong)local_2a0 >> 5)) {
            puVar14 = local_2a0;
            if (7 < (ulonglong)local_2a0[3]) {
              puVar14 = (undefined8 *)*local_2a0;
            }
            if (local_2a0[2] == 7) {
              pwVar11 = L"VERSION";
              lVar13 = 7;
              do {
                if (*(wchar_t *)((longlong)pwVar11 + (longlong)(puVar14 + -0x2806a294)) != *pwVar11)
                goto LAB_14005d466;
                pwVar11 = pwVar11 + 1;
                lVar13 = lVar13 + -1;
              } while (lVar13 != 0);
              plVar10 = local_2a0 + 4;
              if (7 < (ulonglong)local_2a0[7]) {
                plVar10 = (longlong *)*plVar10;
              }
              iVar6 = FUN_1402a8c84(plVar10);
            }
            else {
LAB_14005d466:
              puVar14 = local_2a0;
              if (7 < (ulonglong)local_2a0[3]) {
                puVar14 = (undefined8 *)*local_2a0;
              }
              if (local_2a0[2] == 6) {
                psVar12 = &DAT_1403514b0;
                lVar13 = 6;
                do {
                  if (*(short *)((longlong)psVar12 + (longlong)(puVar14 + -0x2806a296)) != *psVar12)
                  goto LAB_14005d0d0;
                  psVar12 = psVar12 + 1;
                  lVar13 = lVar13 + -1;
                } while (lVar13 != 0);
                plVar10 = local_2a0 + 4;
                if (7 < (ulonglong)local_2a0[7]) {
                  plVar10 = (longlong *)*plVar10;
                }
                uVar7 = FUN_1402a8c84(plVar10);
                *(undefined4 *)(*(longlong *)(param_1 + 0x30) + 8) = uVar7;
              }
            }
          }
        }
        else {
          if (*(int *)(param_1 + 8) < iVar6) {
            FUN_14002b460(&local_2a0);
            FUN_140002a40(&local_288);
            FUN_140043bf0(local_248);
            goto LAB_14005d602;
          }
          if (iVar15 == 1) {
            FUN_14005d670(param_1,(longlong)puStack_298 - (longlong)local_2a0 >> 5,&local_2a0);
          }
          else if (iVar15 == 2) {
            FUN_14005ec10(param_1,(longlong)puStack_298 - (longlong)local_2a0 >> 5,&local_2a0);
          }
          else if ((iVar15 == 3) && (local_2d8 == '\0')) {
            FUN_14005f1d0(param_1,(longlong)puStack_298 - (longlong)local_2a0 >> 5,&local_2a0,iVar6)
            ;
          }
        }
      }
    }
  }
  goto LAB_14005d0d0;
}


=== HEADER @ FUN_1401ed1a4 1401ed1a4

/* WARNING: Function: __chkstk replaced with injection: alloca_probe */
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1401ed1a4(longlong param_1)

{
  int *piVar1;
  undefined4 *puVar2;
  COLORREF *pCVar3;
  DWORD *pDVar4;
  int *piVar5;
  bool bVar6;
  int iVar7;
  int iVar8;
  undefined4 uVar9;
  undefined4 uVar10;
  COLORREF CVar11;
  DWORD DVar12;
  longlong lVar13;
  undefined8 *puVar14;
  longlong lVar15;
  undefined8 uVar16;
  HBRUSH pHVar17;
  HFONT pHVar18;
  undefined8 *puVar19;
  HPEN pHVar20;
  wchar_t *pwVar21;
  uint uVar22;
  undefined4 *puVar23;
  longlong lVar24;
  undefined1 *puVar25;
  longlong lVar26;
  ulonglong uVar27;
  undefined1 auStack_1698 [32];
  undefined8 *local_1678;
  undefined8 *local_1670;
  longlong local_1668;
  undefined4 local_1660 [2];
  longlong local_1658;
  COLORREF local_1650 [2];
  longlong local_1648;
  undefined1 local_1640 [16];
  undefined1 local_1630 [16];
  undefined1 local_1620 [16];
  uint local_1610 [2];
  undefined1 local_1608 [8];
  longlong local_1600;
  COLORREF local_15f8 [2];
  longlong local_15f0;
  undefined1 local_15e8 [16];
  undefined1 local_15d8 [16];
  undefined1 local_15c8 [16];
  undefined4 local_15b8;
  undefined4 uStack_15b4;
  undefined1 local_15b0 [16];
  int local_15a0;
  undefined4 local_159c;
  COLORREF local_1598;
  undefined4 local_1594;
  undefined4 local_1590;
  undefined4 local_158c;
  undefined8 local_1588;
  undefined8 local_1580;
  undefined8 local_1578;
  longlong local_1570;
  undefined1 local_1568 [16];
  undefined1 local_1558 [16];
  undefined1 local_1548 [16];
  undefined1 local_1538 [16];
  undefined1 local_1528 [16];
  undefined1 local_1518 [16];
  undefined1 local_1508 [16];
  undefined8 local_14f8;
  longlong local_14f0;
  longlong local_14e8;
  longlong local_14e0;
  longlong local_14d8;
  longlong local_14d0;
  longlong local_14c8;
  longlong local_14c0;
  longlong local_14b8;
  longlong local_14b0;
  undefined1 local_14a8 [16];
  longlong local_1498;
  longlong local_1490;
  longlong local_1488;
  undefined1 local_1480 [8];
  longlong local_1478;
  longlong local_1470;
  longlong local_1468;
  longlong local_1460;
  longlong local_1458;
  longlong local_1450;
  longlong local_1448;
  COLORREF local_1440 [2];
  longlong local_1438;
  undefined8 local_1430;
  longlong local_1428;
  undefined1 local_1420 [16];
  undefined1 local_1410 [16];
  undefined1 local_1400 [16];
  undefined1 local_13f0 [16];
  undefined1 local_13e0 [8];
  undefined1 local_13d8 [8];
  undefined1 local_13d0 [8];
  undefined1 local_13c8 [8];
  undefined1 local_13c0 [8];
  undefined1 local_13b8 [8];
  undefined1 local_13b0 [8];
  undefined1 local_13a8 [8];
  undefined1 local_13a0 [8];
  undefined1 local_1398 [8];
  undefined1 local_1390 [8];
  undefined1 local_1388 [8];
  undefined1 local_1380 [8];
  undefined1 local_1378 [8];
  int local_1370;
  int iStack_136c;
  int local_1368;
  int iStack_1364;
  undefined1 local_1360 [8];
  undefined1 local_1358 [8];
  undefined1 local_1350 [8];
  longlong local_1348;
  longlong local_1340;
  longlong local_1338;
  longlong local_1330;
  longlong local_1328;
  longlong local_1320;
  longlong local_1318;
  longlong local_1310;
  longlong local_1308;
  longlong local_1300;
  longlong local_12f8;
  longlong local_12f0;
  longlong local_12e8;
  longlong local_12e0;
  longlong local_12d8;
  longlong local_12d0;
  longlong local_12c8;
  longlong local_12c0;
  longlong local_12b8;
  longlong local_12b0;
  longlong local_12a8;
  longlong local_12a0;
  longlong local_1298;
  undefined1 local_1290 [8];
  undefined1 local_1288 [8];
  undefined1 local_1280 [8];
  longlong local_1278;
  undefined1 local_1270 [8];
  longlong local_1268;
  longlong local_1260;
  longlong local_1258;
  longlong local_1250;
  longlong local_1248;
  longlong local_1240;
  longlong local_1238;
  longlong local_1230;
  longlong local_1228;
  longlong local_1220;
  longlong local_1218;
  longlong local_1210;
  longlong local_1208;
  longlong local_1200;
  longlong local_11f8;
  longlong local_11f0;
  longlong local_11e8;
  longlong local_11e0;
  longlong local_11d8;
  longlong local_11d0;
  longlong local_11c8;
  longlong local_11c0;
  longlong local_11b8;
  longlong local_11b0;
  longlong local_11a8;
  longlong local_11a0;
  undefined1 local_1198 [8];
  undefined1 local_1190 [8];
  undefined1 local_1188 [8];
  undefined1 local_1180 [8];
  longlong local_1178;
  longlong local_1170;
  longlong local_1168;
  longlong local_1160;
  longlong local_1158;
  longlong local_1150;
  undefined1 local_1148 [8];
  undefined1 local_1140 [8];
  undefined1 local_1138 [8];
  undefined1 local_1130 [8];
  longlong local_1128;
  longlong local_1120;
  longlong local_1118;
  longlong local_1110;
  longlong local_1108;
  longlong local_1100;
  longlong local_10f8;
  longlong local_10f0;
  longlong local_10e8;
  undefined1 local_10e0 [8];
  undefined1 local_10d8 [8];
  undefined1 local_10d0 [8];
  undefined1 local_10c8 [8];
  undefined1 local_10c0 [8];
  undefined1 local_10b8 [8];
  undefined1 local_10b0 [8];
  undefined1 local_10a8 [8];
  undefined1 local_10a0 [8];
  undefined1 local_1098 [8];
  undefined1 local_1090 [8];
  undefined1 local_1088 [8];
  undefined1 local_1080 [8];
  longlong local_1078;
  longlong local_1070;
  undefined1 local_1068 [8];
  undefined1 local_1060 [8];
  undefined1 local_1058 [8];
  undefined1 local_1050 [8];
  undefined1 local_1048 [8];
  undefined1 local_1040 [8];
  undefined1 local_1038 [8];
  undefined1 local_1030 [8];
  undefined1 local_1028 [8];
  undefined1 local_1020 [8];
  undefined1 local_1018 [8];
  undefined1 local_1010 [8];
  undefined1 local_1008 [8];
  undefined1 local_1000 [8];
  undefined1 local_ff8 [8];
  undefined1 local_ff0 [8];
  undefined1 local_fe8 [8];
  longlong local_fe0;
  longlong local_fd8;
  longlong local_fd0;
  longlong local_fc8;
  longlong local_fc0;
  longlong local_fb8;
  longlong local_fb0;
  longlong local_fa8;
  longlong local_fa0;
  longlong local_f98;
  longlong local_f90;
  longlong local_f88;
  longlong local_f80;
  longlong local_f78;
  longlong local_f70;
  longlong local_f68;
  longlong local_f60;
  longlong local_f58;
  longlong local_f50;
  undefined1 local_f48 [8];
  undefined1 local_f40 [8];
  undefined1 local_f38 [8];
  undefined1 local_f30 [8];
  longlong local_f28;
  longlong local_f20;
  longlong local_f18;
  undefined1 local_f10 [8];
  undefined1 local_f08 [8];
  undefined1 local_f00 [8];
  undefined1 local_ef8 [8];
  undefined1 local_ef0 [8];
  undefined1 local_ee8 [8];
  longlong local_ee0;
  longlong local_ed8;
  undefined1 local_ed0 [8];
  undefined1 local_ec8 [8];
  undefined1 local_ec0 [8];
  undefined1 local_eb8 [8];
  undefined1 local_eb0 [8];
  undefined1 local_ea8 [8];
  undefined1 local_ea0 [8];
  undefined1 local_e98 [8];
  undefined1 local_e90 [8];
  undefined1 local_e88 [8];
  undefined1 local_e80 [8];
  undefined1 local_e78 [8];
  undefined1 local_e70 [8];
  undefined1 local_e68 [8];
  undefined1 local_e60 [8];
  undefined1 local_e58 [8];
  undefined1 local_e50 [8];
  undefined1 local_e48 [8];
  undefined1 local_e40 [8];
  undefined1 local_e38 [8];
  undefined1 local_e30 [8];
  undefined1 local_e28 [8];
  undefined1 local_e20 [8];
  undefined1 local_e18 [8];
  undefined1 local_e10 [8];
  undefined1 local_e08 [8];
  undefined1 local_e00 [8];
  undefined1 local_df8 [8];
  undefined1 local_df0 [8];
  undefined1 local_de8 [8];
  undefined1 local_de0 [8];
  undefined1 local_dd8 [8];
  undefined1 local_dd0 [8];
  undefined1 local_dc8 [8];
  undefined1 local_dc0 [8];
  undefined1 local_db8 [8];
  undefined1 local_db0 [8];
  undefined1 local_da8 [8];
  undefined1 local_da0 [8];
  undefined1 local_d98 [8];
  undefined1 local_d90 [8];
  undefined1 local_d88 [8];
  undefined1 local_d80 [8];
  undefined1 local_d78 [8];
  undefined1 local_d70 [8];
  undefined1 local_d68 [8];
  undefined1 local_d60 [8];
  longlong local_d58;
  longlong local_d50;
  undefined1 local_d48 [8];
  undefined1 local_d40 [8];
  undefined1 local_d38 [8];
  undefined1 local_d30 [8];
  undefined1 local_d28 [8];
  undefined1 local_d20 [8];
  undefined1 local_d18 [8];
  undefined1 local_d10 [8];
  undefined1 local_d08 [8];
  undefined1 local_d00 [8];
  undefined1 local_cf8 [8];
  longlong local_cf0;
  longlong local_ce8;
  longlong local_ce0;
  longlong local_cd8;
  longlong local_cd0;
  longlong local_cc8;
  longlong local_cc0;
  longlong local_cb8;
  longlong local_cb0;
  longlong local_ca8;
  longlong local_ca0;
  longlong local_c98;
  longlong local_c90;
  longlong local_c88;
  longlong local_c80;
  longlong local_c78;
  longlong local_c70;
  longlong local_c68;
  longlong local_c60;
  longlong local_c58;
  longlong local_c50;
  longlong local_c48;
  longlong local_c40;
  longlong local_c38;
  longlong local_c30;
  longlong local_c28;
  longlong local_c20;
  longlong local_c18;
  longlong local_c10;
  longlong local_c08;
  longlong local_c00;
  longlong local_bf8;
  longlong local_bf0;
  longlong local_be8;
  undefined1 local_be0 [8];
  undefined1 local_bd8 [8];
  undefined1 local_bd0 [8];
  undefined1 local_bc8 [8];
  undefined1 local_bc0 [8];
  undefined1 local_bb8 [8];
  undefined1 local_bb0 [8];
  undefined1 local_ba8 [8];
  undefined1 local_ba0 [8];
  undefined1 local_b98 [8];
  undefined1 local_b90 [8];
  undefined1 local_b88 [8];
  undefined1 local_b80 [8];
  undefined1 local_b78 [8];
  undefined1 local_b70 [8];
  undefined1 local_b68 [8];
  undefined1 local_b60 [8];
  undefined1 local_b58 [8];
  undefined1 local_b50 [8];
  undefined1 local_b48 [8];
  undefined1 local_b40 [16];
  undefined1 local_b30 [16];
  undefined1 local_b20 [16];
  undefined1 local_b10 [16];
  undefined1 local_b00 [16];
  undefined1 local_af0 [16];
  undefined1 local_ae0 [16];
  undefined1 local_ad0 [16];
  undefined1 local_ac0 [16];
  undefined1 local_ab0 [16];
  undefined1 local_aa0 [16];
  undefined1 local_a90 [16];
  undefined1 local_a80 [16];
  undefined1 local_a70 [8];
  undefined8 local_a68;
  undefined1 local_a60 [16];
  undefined1 local_a50 [16];
  undefined1 local_a40 [16];
  undefined1 local_a30 [16];
  undefined1 local_a20 [16];
  undefined1 local_a10 [16];
  undefined1 local_a00 [16];
  undefined1 local_9f0 [16];
  undefined1 local_9e0 [16];
  undefined1 local_9d0 [16];
  undefined1 local_9c0 [16];
  undefined1 local_9b0 [8];
  undefined1 local_9a8 [8];
  undefined1 local_9a0 [8];
  undefined1 local_998 [8];
  longlong local_990;
  longlong local_988;
  undefined1 local_980 [8];
  undefined1 local_978 [8];
  undefined1 local_970 [8];
  undefined1 local_968 [8];
  undefined1 local_960 [8];
  longlong local_958;
  undefined1 local_950 [8];
  undefined1 local_948 [8];
  undefined1 local_940 [8];
  undefined1 local_938 [8];
  undefined1 local_930 [8];
  undefined1 local_928 [8];
  undefined1 local_920 [8];
  undefined1 local_918 [8];
  undefined1 local_910 [8];
  undefined1 local_908 [8];
  undefined1 local_900 [8];
  undefined1 local_8f8 [8];
  undefined1 local_8f0 [8];
  undefined1 local_8e8 [8];
  undefined1 local_8e0 [8];
  undefined1 local_8d8 [8];
  undefined1 local_8d0 [8];
  undefined1 local_8c8 [8];
  undefined1 local_8c0 [8];
  undefined1 local_8b8 [8];
  longlong local_8b0;
  longlong local_8a8;
  longlong local_8a0;
  longlong local_898;
  undefined1 local_890 [8];
  undefined1 local_888 [8];
  longlong local_880;
  longlong local_878;
  longlong local_870;
  longlong local_868;
  longlong local_860;
  longlong local_858;
  longlong local_850;
  longlong local_848;
  longlong local_840;
  longlong local_838;
  longlong local_830;
  longlong local_828;
  longlong local_820;
  longlong local_818;
  longlong local_810;
  longlong local_808;
  longlong local_800;
  longlong local_7f8;
  longlong local_7f0;
  longlong local_7e8;
  undefined1 local_7e0 [8];
  undefined1 local_7d8 [8];
  undefined1 local_7d0 [8];
  undefined1 local_7c8 [8];
  undefined1 local_7c0 [8];
  undefined1 local_7b8 [8];
  undefined1 local_7b0 [8];
  undefined1 local_7a8 [8];
  undefined1 local_7a0 [8];
  undefined1 local_798 [8];
  longlong local_790;
  longlong local_788;
  longlong local_780;
  longlong local_778;
  longlong local_770;
  undefined1 local_768 [8];
  longlong local_760;
  longlong local_758;
  longlong local_750;
  longlong local_748;
  longlong local_740;
  longlong local_738;
  longlong local_730;
  longlong local_728;
  longlong local_720;
  longlong local_718;
  longlong local_710;
  longlong local_708;
  undefined1 local_700 [8];
  undefined1 local_6f8 [8];
  undefined1 local_6f0 [8];
  undefined1 local_6e8 [8];
  longlong local_6e0;
  longlong local_6d8;
  longlong local_6d0;
  longlong local_6c8;
  undefined1 local_6c0 [8];
  longlong local_6b8;
  undefined1 local_6b0 [8];
  undefined1 local_6a8 [8];
  longlong local_6a0;
  undefined1 local_698 [8];
  longlong local_690;
  longlong local_688;
  longlong local_680;
  undefined1 local_678 [16];
  undefined1 local_668 [16];
  undefined1 local_658 [16];
  undefined1 local_648 [16];
  undefined1 local_638 [16];
  undefined1 local_628 [16];
  undefined1 local_618 [16];
  undefined1 local_608 [16];
  undefined1 local_5f8 [16];
  undefined1 local_5e8 [16];
  undefined1 local_5d8 [16];
  undefined1 local_5c8 [16];
  undefined1 local_5b8 [16];
  undefined1 local_5a8 [16];
  undefined1 local_598 [16];
  undefined1 local_588 [16];
  undefined4 local_578 [2];
  wchar_t *local_570;
  undefined4 local_568;
  wchar_t *local_560;
  undefined4 local_558;
  wchar_t *local_550;
  undefined4 local_548;
  wchar_t *local_540;
  undefined8 local_538;
  undefined8 uStack_530;
  undefined8 local_528;
  undefined8 uStack_520;
  undefined8 local_518;
  undefined8 uStack_510;
  undefined8 local_508;
  undefined8 uStack_500;
  undefined8 local_4f8;
  undefined8 uStack_4f0;
  undefined8 local_4e8;
  undefined8 uStack_4e0;
  undefined8 local_4d8;
  undefined8 uStack_4d0;
  undefined8 local_4c8;
  undefined8 uStack_4c0;
  undefined1 local_4b8 [96];
  undefined1 local_458 [96];
  undefined1 local_3f8 [8];
  undefined1 local_3f0 [88];
  undefined1 local_398 [8];
  undefined1 local_390 [88];
  undefined1 local_338 [8];
  undefined1 local_330 [88];
  undefined1 local_2d8 [8];
  undefined1 local_2d0 [88];
  undefined4 local_278 [6];
  LOGFONTW local_260 [5];
  undefined1 local_78 [8];
  undefined1 local_70 [8];
  undefined1 local_68 [8];
  undefined1 local_60 [8];
  undefined1 local_58 [8];
  undefined1 local_50 [8];
  undefined1 local_48 [8];
  ulonglong local_40;
  
  local_40 = DAT_1403f19c0 ^ (ulonglong)auStack_1698;
  local_1610[0] = 0;
  (*(code *)PTR__guard_dispatch_icall_1402e8838)();
  FUN_14027c4a4(param_1);
  if (DAT_140403360 == 0) {
    AFX_GLOBAL_DATA::Initialize((AFX_GLOBAL_DATA *)&DAT_140403360);
    DAT_140403360 = 1;
  }
  if (DAT_1404035c4 != 0) {
    return;
  }
  if (DAT_1404035c0 != 0) {
    return;
  }
  if (DAT_140403360 == 0) {
    AFX_GLOBAL_DATA::Initialize((AFX_GLOBAL_DATA *)&DAT_140403360);
    DAT_140403360 = 1;
  }
  if (DAT_1404035e8 < 9) {
    return;
  }
  *(undefined4 *)(param_1 + 0xf4) = 1;
  lVar26 = 0;
  if ((DAT_140404a90 != 0) || (FUN_1401f6198(0,0), DAT_140404a90 != 0)) {
    lVar26 = FUN_1401297ac();
    lVar15 = DAT_140404a90;
    lVar26 = *(longlong *)(lVar26 + 0x18);
    lVar13 = FUN_1401297ac();
    *(longlong *)(lVar13 + 0x18) = lVar15;
  }
  FUN_1401db9a0(local_1608,0);
  puVar14 = (undefined8 *)FUN_1401e33c0(&local_958,DAT_140404a88);
  iVar7 = FUN_1401dbf00(local_1608,*puVar14,L"STYLE_XML");
  LOCK();
  piVar1 = (int *)(local_958 + -8);
  iVar8 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar8 + -1 < 1) {
    (*(code *)PTR__guard_dispatch_icall_1402e8838)
              (*(undefined8 *)(local_958 + -0x18),local_958 + -0x18);
  }
  if (iVar7 == 0) {
    if (lVar26 != 0) {
      lVar15 = FUN_1401297ac();
      *(longlong *)(lVar15 + 0x18) = lVar26;
    }
    goto LAB_1401f5daa;
  }
  lVar15 = FUN_140101490();
  if (lVar15 == 0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  local_1438 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar15);
  local_1438 = local_1438 + 0x18;
  FUN_1401dba84(local_1608,L"STYLE",&local_1438,0);
  SetBuffer(local_1608,local_1438);
  LOCK();
  piVar1 = (int *)(local_1438 + -8);
  iVar8 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar8 + -1 < 1) {
    (*(code *)PTR__guard_dispatch_icall_1402e8838)();
  }
  lVar15 = FUN_140101490();
  if (lVar15 == 0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  local_1668 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar15);
  local_1668 = local_1668 + 0x18;
  piVar1 = (int *)(param_1 + 0x10a38);
  *piVar1 = 0x14;
  if (*(int *)(local_1600 + -0x10) != 0) {
    local_15a0 = 0;
    iVar8 = FUN_1401dba84(local_1608,L"VERSION",&local_1668,0);
    if (iVar8 != 0) {
      FUN_1401db9a0(local_a80,local_1668);
      FUN_1400211a0(local_be0,L"NUMBER");
      FUN_1401de374(local_a80,local_be0,&local_15a0);
      FUN_140005c30(local_be0);
      if (local_15a0 == 0x7d7) {
        FUN_1400211a0(local_bd8,L"TYPE");
        FUN_1401de374(local_a80,local_bd8,piVar1);
        FUN_140005c30(local_bd8);
        if (*piVar1 < 10) {
          *piVar1 = *piVar1 * 10;
        }
        *(undefined4 *)(param_1 + 0x2f0) = 1;
      }
      if ((*(int *)(param_1 + 0x2f0) != 0) &&
         (iVar8 = FUN_1401dba84(local_a80,L"ID_PREFIX",&local_1668,0), iVar8 != 0)) {
        uVar16 = FUN_14009ca50(&local_1668);
        FUN_14009c930(uVar16);
        FUN_14002b8e0(&DAT_140404a98,&local_1668);
      }
      FUN_1401dba08(local_a80);
    }
  }
  if (*(int *)(param_1 + 0x2f0) != 0) {
    iVar8 = FUN_1401dba84(local_1608,L"GLOBALS",&local_1668,0);
    if (iVar8 != 0) {
      FUN_1401db9a0(local_1620,local_1668);
      lVar15 = FUN_140099f20();
      FUN_1400211a0(local_bd0,L"BarText");
      FUN_1401de0c0(local_1620,local_bd0,lVar15 + 0x74);
      FUN_140005c30(local_bd0);
      lVar15 = FUN_140099f20();
      FUN_1400211a0(local_bc8,L"BarFace");
      iVar8 = FUN_1401de0c0(local_1620,local_bc8,lVar15 + 0x60);
      FUN_140005c30(local_bc8);
      if (iVar8 != 0) {
        lVar15 = FUN_140099f20();
        CGdiObject::DeleteObject((CGdiObject *)(lVar15 + 0x118));
        lVar15 = FUN_140099f20();
        lVar13 = FUN_140099f20();
        pHVar17 = CreateSolidBrush(*(COLORREF *)(lVar13 + 0x60));
        Attach(lVar15 + 0x118,pHVar17);
        lVar15 = FUN_140099f20();
        *(undefined4 *)(param_1 + 0xf8) = *(undefined4 *)(lVar15 + 0x60);
      }
      lVar15 = FUN_140099f20();
      FUN_1400211a0(local_bc0,L"ActiveCaption");
      iVar8 = FUN_1401de0c0(local_1620,local_bc0,lVar15 + 0x88);
      FUN_140005c30(local_bc0);
      if (iVar8 != 0) {
        lVar15 = FUN_140099f20();
        uVar9 = *(undefined4 *)(lVar15 + 0x88);
        lVar15 = FUN_140099f20();
        *(undefined4 *)(lVar15 + 0x8c) = uVar9;
        lVar15 = FUN_140099f20();
        CGdiObject::DeleteObject((CGdiObject *)(lVar15 + 0xe8));
        lVar15 = FUN_140099f20();
        lVar13 = FUN_140099f20();
        pHVar17 = CreateSolidBrush(*(COLORREF *)(lVar13 + 0x88));
        Attach(lVar15 + 0xe8,pHVar17);
      }
      lVar15 = FUN_140099f20();
      FUN_1400211a0(local_bb8,L"CaptionText");
      iVar8 = FUN_1401de0c0(local_1620,local_bb8,lVar15 + 0x80);
      FUN_140005c30(local_bb8);
      if (iVar8 != 0) {
        lVar15 = FUN_140099f20();
        uVar9 = *(undefined4 *)(lVar15 + 0x80);
        lVar15 = FUN_140099f20();
        *(undefined4 *)(lVar15 + 0x90) = uVar9;
      }
      lVar15 = FUN_140099f20();
      FUN_1400211a0(local_bb0,L"InactiveCaption");
      FUN_1401de0c0(local_1620,local_bb0,lVar15 + 0x8c);
      FUN_140005c30(local_bb0);
      lVar15 = FUN_140099f20();
      CGdiObject::DeleteObject((CGdiObject *)(lVar15 + 0xf8));
      lVar15 = FUN_140099f20();
      lVar13 = FUN_140099f20();
      pHVar17 = CreateSolidBrush(*(COLORREF *)(lVar13 + 0x8c));
      Attach(lVar15 + 0xf8,pHVar17);
      lVar15 = FUN_140099f20();
      FUN_1400211a0(local_ba8,L"InactiveCaptionText");
      FUN_1401de0c0(local_1620,local_ba8,lVar15 + 0x90);
      FUN_140005c30(local_ba8);
      lVar15 = FUN_140099f20();
      FUN_1400211a0(local_ba0,L"BarShadow");
      FUN_1401de0c0(local_1620,local_ba0,lVar15 + 100);
      FUN_140005c30(local_ba0);
      lVar15 = FUN_140099f20();
      FUN_1400211a0(local_b98,L"BarDkShadow");
      FUN_1401de0c0(local_1620,local_b98,lVar15 + 0x6c);
      FUN_140005c30(local_b98);
      lVar15 = FUN_140099f20();
      FUN_1400211a0(local_b90,L"BarLight");
      FUN_1401de0c0(local_1620,local_b90,lVar15 + 0x70);
      FUN_140005c30(local_b90);
      FUN_1400211a0(local_b88,L"FloatToolBarBorder");
      FUN_1401de0c0(local_1620,local_b88,local_1440);
      FUN_140005c30(local_b88);
      CGdiObject::DeleteObject((CGdiObject *)(param_1 + 0x1d0));
      pHVar17 = CreateSolidBrush(local_1440[0]);
      Attach((CGdiObject *)(param_1 + 0x1d0),pHVar17);
      FUN_1400211a0(local_b80,L"HighlightGradientDark");
      FUN_1401de0c0(local_1620,local_b80,(undefined4 *)(param_1 + 0x24c));
      FUN_140005c30(local_b80);
      FUN_1400211a0(local_b78,L"HighlightGradientLight");
      FUN_1401de0c0(local_1620,local_b78,(undefined4 *)(param_1 + 0x248));
      FUN_140005c30(local_b78);
      puVar23 = (undefined4 *)(param_1 + 0x254);
      *puVar23 = *(undefined4 *)(param_1 + 0x248);
      puVar2 = (undefined4 *)(param_1 + 0x250);
      *puVar2 = *(undefined4 *)(param_1 + 0x24c);
      FUN_1400211a0(local_b70,L"HighlightDnGradientDark");
      FUN_1401de0c0(local_1620,local_b70,puVar23);
      FUN_140005c30(local_b70);
      FUN_1400211a0(local_b68,L"HighlightDnGradientLight");
      FUN_1401de0c0(local_1620,local_b68,puVar2);
      FUN_140005c30(local_b68);
      *(undefined4 *)(param_1 + 0x25c) = *puVar2;
      *(undefined4 *)(param_1 + 600) = *puVar23;
      FUN_1400211a0(local_b60,L"HighlightCheckedGradientDark");
      FUN_1401de0c0(local_1620,local_b60,(undefined4 *)(param_1 + 0x25c));
      FUN_140005c30(local_b60);
      FUN_1400211a0(local_b58,L"HighlightCheckedGradientLight");
      FUN_1401de0c0(local_1620,local_b58,(undefined4 *)(param_1 + 600));
      FUN_140005c30(local_b58);
      FUN_1400211a0(local_b50,L"PressedButtonBorder");
      FUN_1401de0c0(local_1620,local_b50,param_1 + 0x124);
      FUN_140005c30(local_b50);
      lVar15 = FUN_140099f20();
      local_15f8[0] = *(COLORREF *)(lVar15 + 0x48);
      lVar15 = FUN_140099f20();
      local_159c = *(undefined4 *)(lVar15 + 0x4c);
      FUN_1400211a0(local_13e0,L"Highlight");
      uVar22 = 1;
      local_1610[0] = 1;
      iVar8 = FUN_1401de0c0(local_1620,local_13e0,local_15f8);
      if (iVar8 == 0) {
LAB_1401edb0a:
        bVar6 = false;
      }
      else {
        FUN_1400211a0(local_b48,L"HighlightText");
        uVar22 = 3;
        local_1610[0] = 3;
        iVar8 = FUN_1401de0c0(local_1620,local_b48,&local_159c);
        bVar6 = true;
        if (iVar8 == 0) goto LAB_1401edb0a;
      }
      if ((uVar22 & 2) != 0) {
        uVar22 = uVar22 & 0xfffffffd;
        local_1610[0] = uVar22;
        FUN_140005c30(local_b48);
      }
      if ((uVar22 & 1) != 0) {
        FUN_140005c30(local_13e0);
      }
      CVar11 = local_15f8[0];
      if (bVar6) {
        lVar15 = FUN_140099f20();
        *(COLORREF *)(lVar15 + 0x48) = CVar11;
        lVar15 = FUN_140099f20();
        CGdiObject::DeleteObject((CGdiObject *)(lVar15 + 0xb8));
        lVar15 = FUN_140099f20();
        pHVar17 = CreateSolidBrush(local_15f8[0]);
        Attach(lVar15 + 0xb8,pHVar17);
        uVar9 = local_159c;
        lVar15 = FUN_140099f20();
        *(undefined4 *)(lVar15 + 0x4c) = uVar9;
      }
      FUN_1400211a0(local_13d8,L"MenuShadowColor");
      FUN_1401de0c0(local_1620,local_13d8,param_1 + 0xf8);
      FUN_140005c30(local_13d8);
      FUN_1400211a0(local_13d0,L"TOOLTIP");
      uVar9 = FUN_1401de650(local_1620,local_13d0,param_1 + 0x10a3c);
      *(undefined4 *)(param_1 + 0x2fc) = uVar9;
      FUN_140005c30(local_13d0);
      FUN_1401dba08(local_1620);
    }
    uVar27 = 0;
    iVar8 = FUN_1401dba84(local_1608,L"MAINWND",&local_1668,0);
    if (iVar8 != 0) {
      FUN_1401db9a0(local_b40,local_1668);
      FUN_1400056d0(&local_1458);
      iVar8 = FUN_1401dba84(local_b40,L"CAPTION",&local_1458,0);
      if (iVar8 != 0) {
        FUN_1401db9a0(local_15b0,local_1458);
        local_278[0] = 0x1f8;
        uVar16 = FUN_140099f20();
        iVar8 = FUN_140123b18(uVar16,local_278);
        if (iVar8 != 0) {
          FUN_1400211a0(local_13c8,L"FONT");
          FUN_1401de2cc(local_15b0,local_13c8,local_260);
          FUN_140005c30(local_13c8);
          CGdiObject::DeleteObject((CGdiObject *)(param_1 + 0xc550));
          pHVar18 = CreateFontIndirectW(local_260);
          Attach((CGdiObject *)(param_1 + 0xc550),pHVar18);
        }
        FUN_1400211a0(local_13c0,L"ActiveStart");
        FUN_1401de0c0(local_15b0,local_13c0,param_1 + 0xc580);
        FUN_140005c30(local_13c0);
        FUN_1400211a0(local_13b8,L"ActiveFinish");
        FUN_1401de0c0(local_15b0,local_13b8,param_1 + 0xc584);
        FUN_140005c30(local_13b8);
        FUN_1400211a0(local_13b0,L"InactiveStart");
        FUN_1401de0c0(local_15b0,local_13b0,param_1 + 0xc588);
        FUN_140005c30(local_13b0);
        FUN_1400211a0(local_13a8,L"InactiveFinish");
        FUN_1401de0c0(local_15b0,local_13a8,param_1 + 0xc58c);
        FUN_140005c30(local_13a8);
        FUN_1400211a0(local_13a0,L"ActiveText");
        FUN_1401de0c0(local_15b0,local_13a0,param_1 + 0xc590);
        FUN_140005c30(local_13a0);
        FUN_1400211a0(local_1398,L"InactiveText");
        FUN_1401de0c0(local_15b0,local_1398,param_1 + 0xc594);
        FUN_140005c30(local_1398);
        FUN_1400211a0(local_1390,L"ActiveTitleText");
        FUN_1401de0c0(local_15b0,local_1390,param_1 + 0xc598);
        FUN_140005c30(local_1390);
        FUN_1400211a0(local_1388,L"InactiveTitleText");
        FUN_1401de0c0(local_15b0,local_1388,param_1 + 0xc59c);
        FUN_140005c30(local_1388);
        FUN_1400211a0(local_1380,L"TextCenter");
        FUN_1401ddf24(local_15b0,local_1380,param_1 + 0x2f4);
        FUN_140005c30(local_1380);
        puVar14 = (undefined8 *)FUN_1401e3a5c(local_7e0,L"IDB_OFFICE2007_MAINBORDER_CAPTION");
        uVar16 = *puVar14;
        FUN_1400211a0(local_1378,L"BORDER");
        FUN_1401de168(local_15b0,local_1378,param_1 + 0x32f0,uVar16);
        FUN_140005c30(local_1378);
        FUN_140005c30(local_7e0);
        iVar8 = GetSystemMetrics(0x1f);
        local_1370 = GetSystemMetrics(0x1e);
        *(ulonglong *)(param_1 + 0x300) = CONCAT44(iVar8,local_1370);
        iStack_136c = iVar8;
        iVar8 = GetSystemMetrics(0x35);
        local_1368 = GetSystemMetrics(0x34);
        *(ulonglong *)(param_1 + 0x308) = CONCAT44(iVar8,local_1368);
        iStack_1364 = iVar8;
        FUN_1400056d0(&local_1450);
        iVar8 = FUN_1401dba84(local_15b0,L"BUTTONS",&local_1450,0);
        if (iVar8 != 0) {
          FUN_1401db9a0(local_5b8,local_1450);
          puVar14 = (undefined8 *)(param_1 + 0x9d8);
          do {
            FUN_1400056d0(&local_1430);
            FUN_1400056d0(local_1610);
            iVar8 = (int)uVar27;
            if (iVar8 == 1) {
              FUN_140005b50(local_1610,&DAT_1403120e8);
            }
            pwVar21 = L"SMALL";
            if (iVar8 == 0) {
              pwVar21 = L"NORMAL";
            }
            iVar7 = FUN_1401dba84(local_5b8,pwVar21,&local_1430,0);
            if (iVar7 != 0) {
              FUN_1401db9a0(local_a70,local_1430);
              FUN_1400211a0(local_1360,L"ConstSize");
              FUN_1401de4ec(local_a70,local_1360,param_1 + 0x300 + uVar27 * 8);
              FUN_140005c30(local_1360);
              local_15b8 = 0;
              uStack_15b4 = 0;
              FUN_1400211a0(local_1358,L"IconSize");
              iVar7 = FUN_1401de4ec(local_a70,local_1358,&local_15b8);
              FUN_140005c30(local_1358);
              if (iVar7 != 0) {
                lVar15 = uVar27 * 0x198;
                CMFCToolBarImages::Clear((CMFCToolBarImages *)(lVar15 + param_1 + 0x970));
                *(undefined4 *)(puVar14 + -5) = 1;
                *puVar14 = CONCAT44(uStack_15b4,local_15b8);
                puVar19 = (undefined8 *)
                          FUN_140008de0(local_7d0,L"IDB_OFFICE2007_SYS_BTN_CLOSE",local_1610);
                puVar19 = (undefined8 *)FUN_1401e3a5c(local_7d8,*puVar19);
                FUN_14015e2bc(lVar15 + param_1 + 0x970,*puVar19,0);
                FUN_140005c30(local_7d8);
                FUN_140005c30(local_7d0);
                CMFCToolBarImages::Clear((CMFCToolBarImages *)(lVar15 + param_1 + 0xca0));
                *(undefined4 *)(puVar14 + 0x61) = 1;
                puVar14[0x66] = CONCAT44(uStack_15b4,local_15b8);
                puVar19 = (undefined8 *)
                          FUN_140008de0(local_7c0,L"IDB_OFFICE2007_SYS_BTN_RESTORE",local_1610);
                puVar19 = (undefined8 *)FUN_1401e3a5c(local_7c8,*puVar19);
                FUN_14015e2bc(lVar15 + param_1 + 0xca0,*puVar19,0);
                FUN_140005c30(local_7c8);
                FUN_140005c30(local_7c0);
                CMFCToolBarImages::Clear((CMFCToolBarImages *)(lVar15 + param_1 + 0xfd0));
                *(undefined4 *)(puVar14 + 199) = 1;
                puVar14[0xcc] = CONCAT44(uStack_15b4,local_15b8);
                puVar19 = (undefined8 *)
                          FUN_140008de0(local_7b0,L"IDB_OFFICE2007_SYS_BTN_MAXIMIZE",local_1610);
                puVar19 = (undefined8 *)FUN_1401e3a5c(local_7b8,*puVar19);
                FUN_14015e2bc(lVar15 + param_1 + 0xfd0,*puVar19,0);
                FUN_140005c30(local_7b8);
                FUN_140005c30(local_7b0);
                CMFCToolBarImages::Clear((CMFCToolBarImages *)(lVar15 + param_1 + 0x1300));
                *(undefined4 *)(puVar14 + 0x12d) = 1;
                puVar14[0x132] = CONCAT44(uStack_15b4,local_15b8);
                puVar19 = (undefined8 *)
                          FUN_140008de0(local_7a0,L"IDB_OFFICE2007_SYS_BTN_MINIMIZE",local_1610);
                puVar19 = (undefined8 *)FUN_1401e3a5c(local_7a8,*puVar19);
                FUN_14015e2bc(lVar15 + param_1 + 0x1300,*puVar19,0);
                FUN_140005c30(local_7a8);
                FUN_140005c30(local_7a0);
              }
              puVar19 = (undefined8 *)FUN_1401e3a5c(local_798,L"IDB_OFFICE2007_SYS_BTN_BACK");
              uVar16 = *puVar19;
              FUN_1400211a0(local_1350,local_a68);
              FUN_1401dc474(local_1350,param_1 + 0x28f0 + uVar27 * 0x200,uVar16);
              FUN_140005c30(local_1350);
              FUN_140005c30(local_798);
              FUN_1401dba08(local_a70);
            }
            FUN_140005c30(local_1610);
            FUN_140005c30(&local_1430);
            uVar27 = (ulonglong)(iVar8 + 1U);
            puVar14 = puVar14 + 0x33;
          } while ((int)(iVar8 + 1U) < 2);
          FUN_1401dba08(local_5b8);
        }
        LOCK();
        piVar1 = (int *)(local_1450 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1401dba08(local_15b0);
      }
      puVar14 = (undefined8 *)FUN_1401e3a5c(&local_790,L"IDB_OFFICE2007_MAINBORDER");
      uVar16 = *puVar14;
      FUN_1400211a0(&local_1348,L"BORDER");
      FUN_1401de168(local_b40,&local_1348,param_1 + 0x2ef0,uVar16);
      LOCK();
      piVar1 = (int *)(local_1348 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      LOCK();
      piVar1 = (int *)(local_790 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      puVar14 = (undefined8 *)FUN_1401e3a5c(&local_788,L"IDB_OFFICE2007_MDICHILDBORDER");
      uVar16 = *puVar14;
      FUN_1400211a0(&local_1340,L"BORDER_MDICHILD");
      FUN_1401de168(local_b40,&local_1340,param_1 + 0x30f0,uVar16);
      LOCK();
      piVar1 = (int *)(local_1340 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      LOCK();
      piVar1 = (int *)(local_788 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1400211a0(&local_1338,L"MainClientArea");
      iVar7 = FUN_1401de0c0(local_b40,&local_1338,(COLORREF *)(param_1 + 0xc5a0));
      LOCK();
      piVar1 = (int *)(local_1338 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)
                  (*(undefined8 *)(local_1338 + -0x18),local_1338 + -0x18);
      }
      if (iVar7 != 0) {
        CGdiObject::DeleteObject((CGdiObject *)(param_1 + 0xc560));
        pHVar17 = CreateSolidBrush(*(COLORREF *)(param_1 + 0xc5a0));
        Attach((CGdiObject *)(param_1 + 0xc560),pHVar17);
      }
      LOCK();
      piVar1 = (int *)(local_1458 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1401dba08(local_b40);
    }
    bVar6 = false;
    iVar8 = FUN_1401dba84(local_1608,L"MENU",&local_1668,0);
    if (iVar8 != 0) {
      FUN_1401db9a0(local_1630,local_1668);
      FUN_1400211a0(&local_1330,L"Light");
      iVar7 = FUN_1401de0c0(local_1630,&local_1330,(COLORREF *)(param_1 + 0x110));
      LOCK();
      piVar1 = (int *)(local_1330 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)
                  (*(undefined8 *)(local_1330 + -0x18),local_1330 + -0x18);
      }
      if (iVar7 != 0) {
        CGdiObject::DeleteObject((CGdiObject *)(param_1 + 0x180));
        pHVar17 = CreateSolidBrush(*(COLORREF *)(param_1 + 0x110));
        Attach((CGdiObject *)(param_1 + 0x180),pHVar17);
      }
      *(undefined4 *)(param_1 + 0x10c) = 0xff000000;
      FUN_1400211a0(&local_1328,L"Rarely");
      FUN_1401de0c0(local_1630,&local_1328,(undefined4 *)(param_1 + 0x10c));
      LOCK();
      piVar1 = (int *)(local_1328 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1400211a0(&local_1320,L"Border");
      FUN_1401de0c0(local_1630,&local_1320,param_1 + 0x134);
      LOCK();
      piVar1 = (int *)(local_1320 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1400211a0(&local_1318,L"Separator1");
      iVar7 = FUN_1401de0c0(local_1630,&local_1318,(COLORREF *)(param_1 + 0xc664));
      LOCK();
      piVar1 = (int *)(local_1318 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)
                  (*(undefined8 *)(local_1318 + -0x18),local_1318 + -0x18);
      }
      if (iVar7 != 0) {
        CGdiObject::DeleteObject((CGdiObject *)(param_1 + 0x1e0));
        pHVar20 = CreatePen(0,1,*(COLORREF *)(param_1 + 0xc664));
        Attach((CGdiObject *)(param_1 + 0x1e0),pHVar20);
      }
      FUN_1400211a0(&local_1310,L"Separator2");
      iVar7 = FUN_1401de0c0(local_1630,&local_1310,(COLORREF *)(param_1 + 0xc668));
      LOCK();
      piVar1 = (int *)(local_1310 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)
                  (*(undefined8 *)(local_1310 + -0x18),local_1310 + -0x18);
      }
      if (iVar7 != 0) {
        CGdiObject::DeleteObject((CGdiObject *)(param_1 + 0xc530));
        pHVar20 = CreatePen(0,1,*(COLORREF *)(param_1 + 0xc668));
        Attach((CGdiObject *)(param_1 + 0xc530),pHVar20);
      }
      local_1598 = 0xffffffff;
      FUN_1400211a0(&local_1308,L"GroupBackground");
      iVar7 = FUN_1401de0c0(local_1630,&local_1308,&local_1598);
      LOCK();
      piVar1 = (int *)(local_1308 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)
                  (*(undefined8 *)(local_1308 + -0x18),local_1308 + -0x18);
      }
      if (iVar7 != 0) {
        CGdiObject::DeleteObject((CGdiObject *)(param_1 + 0xc570));
        pHVar17 = CreateSolidBrush(local_1598);
        Attach((CGdiObject *)(param_1 + 0xc570),pHVar17);
      }
      FUN_1400211a0(&local_1300,L"GroupText");
      FUN_1401de0c0(local_1630,&local_1300,param_1 + 0xc66c);
      LOCK();
      piVar1 = (int *)(local_1300 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1400211a0(&local_12f8,L"ItemBorder");
      iVar7 = FUN_1401de0c0(local_1630,&local_12f8,(COLORREF *)(param_1 + 0x138));
      LOCK();
      piVar1 = (int *)(local_12f8 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)
                  (*(undefined8 *)(local_12f8 + -0x18),local_12f8 + -0x18);
      }
      if (iVar7 != 0) {
        CGdiObject::DeleteObject((CGdiObject *)(param_1 + 0x1f0));
        pHVar20 = CreatePen(0,1,*(COLORREF *)(param_1 + 0x138));
        Attach((CGdiObject *)(param_1 + 0x1f0),pHVar20);
      }
      FUN_1400211a0(&local_12f0,L"BorderSize");
      FUN_1401de374(local_1630,&local_12f0,param_1 + 0xf4);
      LOCK();
      piVar1 = (int *)(local_12f0 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      puVar14 = (undefined8 *)FUN_1401e3a5c(&local_780,L"IDB_OFFICE2007_MENU_ITEM_BACK");
      uVar16 = *puVar14;
      FUN_1400211a0(&local_12e8,L"ItemBack");
      FUN_1401de168(local_1630,&local_12e8,param_1 + 0x3af0,uVar16);
      LOCK();
      piVar1 = (int *)(local_12e8 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      LOCK();
      piVar1 = (int *)(local_780 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      puVar14 = (undefined8 *)FUN_1401e3a5c(&local_778,L"IDB_OFFICE2007_MENU_ITEM_MARKER_C");
      uVar16 = *puVar14;
      FUN_1400211a0(&local_12e0,L"ItemCheck");
      FUN_1401de594(local_1630,&local_12e0,param_1 + 0x1af8,uVar16);
      LOCK();
      piVar1 = (int *)(local_12e0 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      LOCK();
      piVar1 = (int *)(local_778 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      puVar14 = (undefined8 *)FUN_1401e3a5c(&local_770,L"IDB_OFFICE2007_MENU_ITEM_MARKER_R");
      uVar16 = *puVar14;
      FUN_1400211a0(&local_12d8,L"ItemRadio");
      FUN_1401de594(local_1630,&local_12d8,param_1 + 0x1c90,uVar16);
      LOCK();
      piVar1 = (int *)(local_12d8 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      LOCK();
      piVar1 = (int *)(local_770 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      puVar14 = (undefined8 *)FUN_1401e3a5c(&local_760,L"IDB_OFFICE2007_MENU_ITEM_SHOWALL");
      uVar16 = *puVar14;
      FUN_1400211a0(&local_12d0,L"ItemShowAll");
      FUN_1401de168(local_1630,&local_12d0,param_1 + 0x3cf0,uVar16);
      LOCK();
      piVar1 = (int *)(local_12d0 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      LOCK();
      piVar1 = (int *)(local_760 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      puVar14 = (undefined8 *)FUN_1401e3a5c(&local_758,L"IDB_OFFICE2007_MENU_BTN");
      uVar16 = *puVar14;
      FUN_1400211a0(&local_12c8,L"Highlighted");
      FUN_1401de168(local_1630,&local_12c8,param_1 + 0x3ef0,uVar16);
      LOCK();
      piVar1 = (int *)(local_12c8 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      LOCK();
      piVar1 = (int *)(local_758 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      puVar14 = (undefined8 *)FUN_1401e3a5c(&local_750,L"IDB_OFFICE2007_MENU_BTN_DISABLED");
      uVar16 = *puVar14;
      FUN_1400211a0(&local_12c0,L"HighlightedDisabled");
      FUN_1401de168(local_1630,&local_12c0,param_1 + 0x40f0,uVar16);
      LOCK();
      piVar1 = (int *)(local_12c0 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      LOCK();
      piVar1 = (int *)(local_750 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      puVar14 = (undefined8 *)FUN_1401e3a5c(&local_748,L"IDB_OFFICE2007_MENU_BTN_VERT_SEPARATOR");
      uVar16 = *puVar14;
      FUN_1400211a0(&local_12b8,L"ButtonBorder");
      FUN_1401de168(local_1630,&local_12b8,param_1 + 0x42f0,uVar16);
      LOCK();
      piVar1 = (int *)(local_12b8 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      LOCK();
      piVar1 = (int *)(local_748 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      puVar14 = (undefined8 *)FUN_1401e3a5c(&local_740,L"IDB_OFFICE2007_MENU_BTN_SCROLL_T");
      uVar16 = *puVar14;
      FUN_1400211a0(&local_12b0,L"ScrollBtn_T");
      FUN_1401de168(local_1630,&local_12b0,param_1 + 0x44f0,uVar16);
      LOCK();
      piVar1 = (int *)(local_12b0 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      LOCK();
      piVar1 = (int *)(local_740 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      puVar14 = (undefined8 *)FUN_1401e3a5c(&local_738,L"IDB_OFFICE2007_MENU_BTN_SCROLL_B");
      uVar16 = *puVar14;
      FUN_1400211a0(&local_12a8,L"ScrollBtn_B");
      FUN_1401de168(local_1630,&local_12a8,param_1 + 0x46f0,uVar16);
      LOCK();
      piVar1 = (int *)(local_12a8 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      LOCK();
      piVar1 = (int *)(local_738 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1400211a0(&local_12a0,L"TextNormal");
      FUN_1401de0c0(local_1630,&local_12a0,(undefined4 *)(param_1 + 0xc5cc));
      LOCK();
      piVar1 = (int *)(local_12a0 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1400211a0(&local_1298,L"TextHighlighted");
      FUN_1401de0c0(local_1630,&local_1298,param_1 + 0xc5d0);
      LOCK();
      piVar1 = (int *)(local_1298 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1400211a0(local_1290,L"TextDisabled");
      FUN_1401de0c0(local_1630,local_1290,param_1 + 0xc5d4);
      FUN_140005c30(local_1290);
      local_1660[0] = *(undefined4 *)(param_1 + 0xc5cc);
      FUN_1400056d0(&local_1460);
      iVar8 = FUN_1401dba84(local_1630,L"COLORS",&local_1460,0);
      if (iVar8 == 0) {
        FUN_1400211a0(local_1270,L"ImagesColor");
        FUN_1401de0c0(local_1630,local_1270,local_1660);
        FUN_140005c30(local_1270);
        FUN_140146504(0,local_1660[0]);
        FUN_140146504(5,local_1660[0]);
      }
      else {
        FUN_1401db9a0(local_a60,local_1460);
        FUN_1400211a0(local_1288,L"Black");
        FUN_1401de0c0(local_a60,local_1288,local_1660);
        FUN_140005c30(local_1288);
        FUN_140146504(0,local_1660[0]);
        FUN_1400211a0(local_1280,L"Black2");
        FUN_1401de0c0(local_a60,local_1280,local_1660);
        FUN_140005c30(local_1280);
        FUN_140146504(5,local_1660[0]);
        local_578[0] = 1;
        local_570 = L"Gray";
        local_568 = 2;
        local_560 = L"LtGray";
        local_558 = 3;
        local_550 = L"White";
        lVar15 = 4;
        local_548 = 4;
        local_540 = L"DkGray";
        puVar23 = local_578;
        do {
          FUN_1400211a0(&local_1278,*(undefined8 *)(puVar23 + 2));
          iVar7 = FUN_1401de0c0(local_a60,&local_1278,local_1660);
          LOCK();
          piVar1 = (int *)(local_1278 + -8);
          iVar8 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar8 + -1 < 1) {
            (*(code *)PTR__guard_dispatch_icall_1402e8838)
                      (*(undefined8 *)(local_1278 + -0x18),local_1278 + -0x18);
          }
          if (iVar7 != 0) {
            FUN_140146504(*puVar23,local_1660[0]);
          }
          puVar23 = puVar23 + 4;
          lVar15 = lVar15 + -1;
        } while (lVar15 != 0);
        FUN_1401dba08(local_a60);
      }
      LOCK();
      piVar1 = (int *)(local_1460 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1401dba08(local_1630);
    }
    iVar8 = FUN_1401dba84(local_1608,L"BARS",&local_1668,0);
    uVar9 = (undefined4)DAT_140398678;
    if (iVar8 != 0) {
      FUN_1401db9a0(local_14a8,local_1668);
      FUN_1400056d0(&local_1648);
      iVar8 = FUN_1401dba84(local_14a8,L"DEFAULT",&local_1648,0);
      if (iVar8 != 0) {
        FUN_1401db9a0(local_a50,local_1648);
        FUN_1400211a0(&local_1268,L"Bkgnd");
        iVar7 = FUN_1401de0c0(local_a50,&local_1268,(COLORREF *)(param_1 + 0x108));
        LOCK();
        piVar1 = (int *)(local_1268 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)
                    (*(undefined8 *)(local_1268 + -0x18),local_1268 + -0x18);
        }
        if (iVar7 != 0) {
          CGdiObject::DeleteObject((CGdiObject *)(param_1 + 0x160));
          pHVar17 = CreateSolidBrush(*(COLORREF *)(param_1 + 0x108));
          Attach((CGdiObject *)(param_1 + 0x160),pHVar17);
        }
        FUN_1400211a0(&local_1260,L"GradientLight");
        FUN_1401de0c0(local_a50,&local_1260,(undefined4 *)(param_1 + 0x218));
        LOCK();
        piVar1 = (int *)(local_1260 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        *(undefined4 *)(param_1 + 0x214) = *(undefined4 *)(param_1 + 0x218);
        FUN_1400211a0(&local_1258,L"GradientDark");
        FUN_1401de0c0(local_a50,&local_1258,(undefined4 *)(param_1 + 0x214));
        LOCK();
        piVar1 = (int *)(local_1258 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1401dba08(local_a50);
      }
      iVar8 = FUN_1401dba84(local_14a8,L"TOOLBAR",&local_1648,0);
      if (iVar8 != 0) {
        FUN_1401db9a0(local_15e8,local_1648);
        puVar23 = (undefined4 *)(param_1 + 0x220);
        *puVar23 = *(undefined4 *)(param_1 + 0x218);
        puVar2 = (undefined4 *)(param_1 + 0x21c);
        *puVar2 = *(undefined4 *)(param_1 + 0x214);
        local_1678 = (undefined8 *)CONCAT44(local_1678._4_4_,1);
        uVar10 = FUN_140205128(*(undefined4 *)(param_1 + 0x214),*(undefined4 *)(param_1 + 0x218),
                               uVar9,1);
        *(undefined4 *)(param_1 + 0x224) = uVar10;
        FUN_1400211a0(&local_1250,L"GradientLight");
        FUN_1401de0c0(local_15e8,&local_1250,puVar23);
        LOCK();
        piVar1 = (int *)(local_1250 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400211a0(&local_1248,L"GradientDark");
        FUN_1401de0c0(local_15e8,&local_1248,puVar2);
        LOCK();
        piVar1 = (int *)(local_1248 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        *(undefined4 *)(param_1 + 0x228) = *puVar23;
        *(undefined4 *)(param_1 + 0x22c) = *puVar2;
        FUN_1400211a0(&local_1240,L"GradientVertLight");
        FUN_1401de0c0(local_15e8,&local_1240,(undefined4 *)(param_1 + 0x228));
        LOCK();
        piVar1 = (int *)(local_1240 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400211a0(&local_1238,L"GradientVertDark");
        FUN_1401de0c0(local_15e8,&local_1238,(undefined4 *)(param_1 + 0x22c));
        LOCK();
        piVar1 = (int *)(local_1238 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400211a0(&local_1230,L"CustomizeButtonGradientLight");
        FUN_1401de0c0(local_15e8,&local_1230,param_1 + 0x234);
        LOCK();
        piVar1 = (int *)(local_1230 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400211a0(&local_1228,L"CustomizeButtonGradientDark");
        FUN_1401de0c0(local_15e8,&local_1228,param_1 + 0x230);
        LOCK();
        piVar1 = (int *)(local_1228 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        puVar14 = (undefined8 *)FUN_1401e3a5c(&local_730,L"IDB_OFFICE2007_GRIPPER");
        uVar16 = *puVar14;
        FUN_1400211a0(&local_1220,L"GRIPPER");
        FUN_1401de594(local_15e8,&local_1220,param_1 + 0x310,uVar16);
        LOCK();
        piVar1 = (int *)(local_1220 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_730 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        puVar14 = (undefined8 *)FUN_1401e3a5c(&local_728,L"IDB_OFFICE2007_TEAR");
        uVar16 = *puVar14;
        FUN_1400211a0(&local_1218,L"TEAR");
        FUN_1401de594(local_15e8,&local_1218,param_1 + 0x4a8,uVar16);
        LOCK();
        piVar1 = (int *)(local_1218 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_728 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        puVar14 = (undefined8 *)FUN_1401e3a5c(&local_720,L"IDB_OFFICE2007_TOOLBAR_BTN");
        uVar16 = *puVar14;
        FUN_1400211a0(&local_1210,L"BUTTON");
        FUN_1401de168(local_15e8,&local_1210,param_1 + 0x48f0,uVar16);
        LOCK();
        piVar1 = (int *)(local_1210 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_720 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        puVar14 = (undefined8 *)FUN_1401e3a5c(&local_718,L"IDB_OFFICE2007_TOOLBAR_BORDER");
        uVar16 = *puVar14;
        FUN_1400211a0(&local_1208,L"BORDER");
        FUN_1401de168(local_15e8,&local_1208,param_1 + 0x22f0,uVar16);
        LOCK();
        piVar1 = (int *)(local_1208 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_718 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        lVar15 = FUN_140099f20();
        uVar10 = *(undefined4 *)(lVar15 + 0x74);
        *(undefined4 *)(param_1 + 0xc5c0) = uVar10;
        *(undefined4 *)(param_1 + 0xc5c4) = uVar10;
        FUN_1400211a0(&local_1200,L"TextNormal");
        FUN_1401de0c0(local_15e8,&local_1200,(undefined4 *)(param_1 + 0xc5c0));
        LOCK();
        piVar1 = (int *)(local_1200 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400211a0(&local_11f8,L"TextHighlighted");
        FUN_1401de0c0(local_15e8,&local_11f8,(undefined4 *)(param_1 + 0xc5c4));
        LOCK();
        piVar1 = (int *)(local_11f8 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400211a0(&local_11f0,L"TextDisabled");
        FUN_1401de0c0(local_15e8,&local_11f0,param_1 + 0xc5c8);
        LOCK();
        piVar1 = (int *)(local_11f0 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400211a0(&local_11e8,L"BottomLineColor");
        pCVar3 = (COLORREF *)(param_1 + 0x238);
        iVar7 = FUN_1401de0c0(local_15e8,&local_11e8,pCVar3);
        LOCK();
        piVar1 = (int *)(local_11e8 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)
                    (*(undefined8 *)(local_11e8 + -0x18),local_11e8 + -0x18);
        }
        if (iVar7 != 0) {
          CGdiObject::DeleteObject((CGdiObject *)(param_1 + 0x298));
          pHVar20 = CreatePen(0,1,*pCVar3);
          Attach((CGdiObject *)(param_1 + 0x298),pHVar20);
        }
        CGdiObject::DeleteObject((CGdiObject *)(param_1 + 0xc540));
        CVar11 = FUN_140204968(*pCVar3,0xffffff,0x5f);
        pHVar20 = CreatePen(0,1,CVar11);
        Attach((CGdiObject *)(param_1 + 0xc540),pHVar20);
        CGdiObject::DeleteObject((CGdiObject *)(param_1 + 0x2a8));
        pHVar20 = CreatePen(0,1,0xffffff);
        Attach((CGdiObject *)(param_1 + 0x2a8),pHVar20);
        FUN_1401dba08(local_15e8);
      }
      iVar8 = FUN_1401dba84(local_14a8,L"MENUBAR",&local_1648,0);
      if (iVar8 != 0) {
        FUN_1401db9a0(local_1538,local_1648);
        puVar23 = (undefined4 *)(param_1 + 0xc5a4);
        *puVar23 = *(undefined4 *)(param_1 + 0x220);
        puVar2 = (undefined4 *)(param_1 + 0xc5a8);
        *puVar2 = *(undefined4 *)(param_1 + 0x21c);
        FUN_1400211a0(&local_11e0,L"GradientLight");
        FUN_1401de0c0(local_1538,&local_11e0,puVar23);
        LOCK();
        piVar1 = (int *)(local_11e0 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400211a0(&local_11d8,L"GradientDark");
        FUN_1401de0c0(local_1538,&local_11d8,puVar2);
        LOCK();
        piVar1 = (int *)(local_11d8 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        *(undefined4 *)(param_1 + 0xc5ac) = *puVar23;
        *(undefined4 *)(param_1 + 0xc5b0) = *puVar2;
        FUN_1400211a0(&local_11d0,L"GradientVertLight");
        FUN_1401de0c0(local_1538,&local_11d0,(undefined4 *)(param_1 + 0xc5ac));
        LOCK();
        piVar1 = (int *)(local_11d0 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400211a0(&local_11c8,L"GradientVertDark");
        FUN_1401de0c0(local_1538,&local_11c8,(undefined4 *)(param_1 + 0xc5b0));
        LOCK();
        piVar1 = (int *)(local_11c8 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        *(undefined4 *)(param_1 + 0xc5b4) = *(undefined4 *)(param_1 + 0xc5c0);
        *(undefined4 *)(param_1 + 0xc5b8) = *(undefined4 *)(param_1 + 0xc5c4);
        *(undefined4 *)(param_1 + 0xc5bc) = *(undefined4 *)(param_1 + 0xc5c8);
        FUN_1400211a0(&local_11c0,L"TextNormal");
        FUN_1401de0c0(local_1538,&local_11c0,(undefined4 *)(param_1 + 0xc5b4));
        LOCK();
        piVar1 = (int *)(local_11c0 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400211a0(&local_11b8,L"TextHighlighted");
        FUN_1401de0c0(local_1538,&local_11b8,(undefined4 *)(param_1 + 0xc5b8));
        LOCK();
        piVar1 = (int *)(local_11b8 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400211a0(&local_11b0,L"TextDisabled");
        FUN_1401de0c0(local_1538,&local_11b0,(undefined4 *)(param_1 + 0xc5bc));
        LOCK();
        piVar1 = (int *)(local_11b0 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        puVar14 = (undefined8 *)FUN_1401e3a5c(&local_710,L"IDB_OFFICE2007_MENUBAR_BTN");
        uVar16 = *puVar14;
        FUN_1400211a0(&local_11a8,L"BUTTON");
        FUN_1401de168(local_1538,&local_11a8,param_1 + 0x38f0,uVar16);
        LOCK();
        piVar1 = (int *)(local_11a8 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_710 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1401dba08(local_1538);
      }
      iVar8 = FUN_1401dba84(local_14a8,L"POPUPBAR",&local_1648,0);
      if (iVar8 != 0) {
        FUN_1401db9a0(local_678,local_1648);
        puVar14 = (undefined8 *)FUN_1401e3a5c(&local_708,L"IDB_OFFICE2007_POPUPMENU_BORDER");
        uVar16 = *puVar14;
        FUN_1400211a0(&local_11a0,L"BORDER");
        FUN_1401de168(local_678,&local_11a0,param_1 + 0x34f0,uVar16);
        LOCK();
        piVar1 = (int *)(local_11a0 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_708 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400056d0(&local_1468);
        iVar8 = FUN_1401dba84(local_678,L"RESIZEBAR",&local_1468,0);
        if (iVar8 != 0) {
          FUN_1401db9a0(local_b30,local_1468);
          puVar14 = (undefined8 *)FUN_1401e3a5c(local_700,L"IDB_OFFICE2007_POPUPMENU_RESIZEBAR");
          uVar16 = *puVar14;
          FUN_1400211a0(local_1198,L"BACK");
          FUN_1401de168(local_b30,local_1198,param_1 + 0x36f0,uVar16);
          FUN_140005c30(local_1198);
          FUN_140005c30(local_700);
          puVar14 = (undefined8 *)
                    FUN_1401e3a5c(local_6f8,L"IDB_OFFICE2007_POPUPMENU_RESIZEBAR_ICON_HV");
          uVar16 = *puVar14;
          FUN_1400211a0(local_1190,L"ICON_HV");
          FUN_1401de594(local_b30,local_1190,param_1 + 0x1630,uVar16);
          FUN_140005c30(local_1190);
          FUN_140005c30(local_6f8);
          puVar14 = (undefined8 *)
                    FUN_1401e3a5c(local_6f0,L"IDB_OFFICE2007_POPUPMENU_RESIZEBAR_ICON_HVT");
          uVar16 = *puVar14;
          FUN_1400211a0(local_1188,L"ICON_HVT");
          FUN_1401de594(local_b30,local_1188,param_1 + 0x17c8,uVar16);
          FUN_140005c30(local_1188);
          FUN_140005c30(local_6f0);
          puVar14 = (undefined8 *)
                    FUN_1401e3a5c(local_6e8,L"IDB_OFFICE2007_POPUPMENU_RESIZEBAR_ICON_V");
          uVar16 = *puVar14;
          FUN_1400211a0(local_1180,L"ICON_V");
          FUN_1401de594(local_b30,local_1180,param_1 + 0x1960,uVar16);
          FUN_140005c30(local_1180);
          FUN_140005c30(local_6e8);
          FUN_1401dba08(local_b30);
        }
        LOCK();
        piVar1 = (int *)(local_1468 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1401dba08(local_678);
      }
      iVar8 = FUN_1401dba84(local_14a8,L"STATUSBAR",&local_1648,0);
      if (iVar8 != 0) {
        FUN_1401db9a0(local_1518,local_1648);
        puVar14 = (undefined8 *)FUN_1401e3a5c(&local_6e0,L"IDB_OFFICE2007_STATUSBAR_BACK");
        uVar16 = *puVar14;
        FUN_1400211a0(&local_1178,L"BACK");
        FUN_1401de168(local_1518,&local_1178,param_1 + 0x24f0,uVar16);
        LOCK();
        piVar1 = (int *)(local_1178 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_6e0 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        puVar14 = (undefined8 *)FUN_1401e3a5c(&local_6d8,L"IDB_OFFICE2007_STATUSBAR_BACK_EXT");
        uVar16 = *puVar14;
        FUN_1400211a0(&local_1170,L"BACK_EXT");
        FUN_1401de168(local_1518,&local_1170,param_1 + 0x26f0,uVar16);
        LOCK();
        piVar1 = (int *)(local_1170 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_6d8 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        puVar14 = (undefined8 *)FUN_1401e3a5c(&local_6d0,L"IDB_OFFICE2007_STATUSBAR_PANEBORDER");
        uVar16 = *puVar14;
        FUN_1400211a0(&local_1168,L"PANEBORDER");
        FUN_1401de594(local_1518,&local_1168,param_1 + 0x640,uVar16);
        LOCK();
        piVar1 = (int *)(local_1168 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_6d0 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        puVar14 = (undefined8 *)FUN_1401e3a5c(&local_6c8,L"IDB_OFFICE2007_STATUSBAR_SIZEBOX");
        uVar16 = *puVar14;
        FUN_1400211a0(&local_1160,L"SIZEBOX");
        FUN_1401de594(local_1518,&local_1160,param_1 + 0x7d8,uVar16);
        LOCK();
        piVar1 = (int *)(local_1160 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_6c8 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        *(undefined4 *)(param_1 + 0xc5d8) = *(undefined4 *)(param_1 + 0xc5b4);
        *(undefined4 *)(param_1 + 0xc5dc) = *(undefined4 *)(param_1 + 0xc5bc);
        *(undefined4 *)(param_1 + 0xc5e0) = *(undefined4 *)(param_1 + 0xc5bc);
        FUN_1400211a0(&local_1158,L"TextNormal");
        FUN_1401de0c0(local_1518,&local_1158,(undefined4 *)(param_1 + 0xc5d8));
        LOCK();
        piVar1 = (int *)(local_1158 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400211a0(&local_1150,L"TextDisabled");
        FUN_1401de0c0(local_1518,&local_1150,(undefined4 *)(param_1 + 0xc5dc));
        LOCK();
        piVar1 = (int *)(local_1150 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400211a0(local_1148,L"TextExtendedDisabled");
        FUN_1401de0c0(local_1518,local_1148,(undefined4 *)(param_1 + 0xc5e0));
        FUN_140005c30(local_1148);
        FUN_1401dba08(local_1518);
      }
      iVar8 = FUN_1401dba84(local_14a8,L"CAPTIONBAR",&local_1648,0);
      if (iVar8 != 0) {
        FUN_1401db9a0(local_a40,local_1648);
        FUN_1400211a0(local_1140,L"GradientLight");
        FUN_1401de0c0(local_a40,local_1140,param_1 + 0x264);
        FUN_140005c30(local_1140);
        FUN_1400211a0(local_1138,L"GradientDark");
        FUN_1401de0c0(local_a40,local_1138,param_1 + 0x268);
        FUN_140005c30(local_1138);
        FUN_1400211a0(local_1130,L"TextNormal");
        FUN_1401de0c0(local_a40,local_1130,param_1 + 0xc670);
        FUN_140005c30(local_1130);
        FUN_1401dba08(local_a40);
      }
      LOCK();
      piVar1 = (int *)(local_1648 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1401dba08(local_14a8);
    }
    if (*(int *)(param_1 + 0x10c) == -0x1000000) {
      *(undefined4 *)(param_1 + 0x10c) = *(undefined4 *)(param_1 + 0x108);
    }
    CGdiObject::DeleteObject((CGdiObject *)(param_1 + 0x170));
    pHVar17 = CreateSolidBrush(*(COLORREF *)(param_1 + 0x10c));
    Attach((CGdiObject *)(param_1 + 0x170),pHVar17);
    if (DAT_140403360 == 0) {
      AFX_GLOBAL_DATA::Initialize((AFX_GLOBAL_DATA *)&DAT_140403360);
      DAT_140403360 = 1;
    }
    *(undefined4 *)(param_1 + 0xc5e4) = DAT_1404033d8;
    if (DAT_140403360 == 0) {
      AFX_GLOBAL_DATA::Initialize((AFX_GLOBAL_DATA *)&DAT_140403360);
      DAT_140403360 = 1;
    }
    *(undefined4 *)(param_1 + 0xc5e8) = DAT_14040338c;
    *(undefined4 *)(param_1 + 0xc5ec) = *(undefined4 *)(param_1 + 0x138);
    if (DAT_140403360 == 0) {
      AFX_GLOBAL_DATA::Initialize((AFX_GLOBAL_DATA *)&DAT_140403360);
      DAT_140403360 = 1;
    }
    *(undefined4 *)(param_1 + 0xc5f0) = DAT_1404033a8;
    iVar8 = FUN_1401dba84(local_1608,L"EDIT",&local_1668,0);
    if (iVar8 != 0) {
      FUN_1401db9a0(local_b20,local_1668);
      FUN_1400211a0(&local_1128,L"BorderNormal");
      FUN_1401de0c0(local_b20,&local_1128,(undefined4 *)(param_1 + 0xc5e4));
      LOCK();
      piVar1 = (int *)(local_1128 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1400211a0(&local_1120,L"BorderHighlighted");
      FUN_1401de0c0(local_b20,&local_1120,(undefined4 *)(param_1 + 0xc5ec));
      LOCK();
      piVar1 = (int *)(local_1120 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1400211a0(&local_1118,L"BorderDisabled");
      FUN_1401de0c0(local_b20,&local_1118,param_1 + 0xc5e8);
      LOCK();
      piVar1 = (int *)(local_1118 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1400211a0(&local_1110,L"Selection");
      FUN_1401de0c0(local_b20,&local_1110,param_1 + 0xc5f0);
      LOCK();
      piVar1 = (int *)(local_1110 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1401dba08(local_b20);
    }
    if (DAT_140403360 == 0) {
      AFX_GLOBAL_DATA::Initialize((AFX_GLOBAL_DATA *)&DAT_140403360);
      DAT_140403360 = 1;
    }
    *(undefined4 *)(param_1 + 0xc5f4) = DAT_1404033d8;
    if (DAT_140403360 == 0) {
      AFX_GLOBAL_DATA::Initialize((AFX_GLOBAL_DATA *)&DAT_140403360);
      DAT_140403360 = 1;
    }
    *(undefined4 *)(param_1 + 0xc5f8) = DAT_14040338c;
    uVar10 = *(undefined4 *)(param_1 + 0x138);
    *(undefined4 *)(param_1 + 0xc600) = uVar10;
    *(undefined4 *)(param_1 + 0xc5fc) = uVar10;
    *(undefined4 *)(param_1 + 0xc60c) = *(undefined4 *)(param_1 + 0xc5f4);
    *(undefined4 *)(param_1 + 0xc630) = uVar10;
    *(undefined4 *)(param_1 + 0xc624) = uVar10;
    if (DAT_140403360 == 0) {
      AFX_GLOBAL_DATA::Initialize((AFX_GLOBAL_DATA *)&DAT_140403360);
      DAT_140403360 = 1;
    }
    *(undefined4 *)(param_1 + 0xc634) = DAT_1404033a8;
    *(undefined4 *)(param_1 + 0xc604) = *(undefined4 *)(param_1 + 0x21c);
    *(undefined4 *)(param_1 + 0xc608) = *(undefined4 *)(param_1 + 0x220);
    if (DAT_140403360 == 0) {
      AFX_GLOBAL_DATA::Initialize((AFX_GLOBAL_DATA *)&DAT_140403360);
      DAT_140403360 = 1;
    }
    uVar10 = DAT_140403388;
    *(undefined4 *)(param_1 + 0xc610) = DAT_140403388;
    *(undefined4 *)(param_1 + 0xc614) = uVar10;
    *(undefined4 *)(param_1 + 0xc628) = *(undefined4 *)(param_1 + 0x24c);
    *(undefined4 *)(param_1 + 0xc62c) = *(undefined4 *)(param_1 + 0x248);
    *(undefined4 *)(param_1 + 0xc61c) = *(undefined4 *)(param_1 + 0x254);
    *(undefined4 *)(param_1 + 0xc620) = *(undefined4 *)(param_1 + 0x250);
    iVar8 = FUN_1401dba84(local_1608,L"COMBO",&local_1668,0);
    if (iVar8 != 0) {
      FUN_1401db9a0(local_1420,local_1668);
      FUN_1400211a0(&local_1108,L"BorderNormal");
      FUN_1401de0c0(local_1420,&local_1108,param_1 + 0xc5f4);
      LOCK();
      piVar1 = (int *)(local_1108 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1400211a0(&local_1100,L"BorderHighlighted");
      FUN_1401de0c0(local_1420,&local_1100,param_1 + 0xc600);
      LOCK();
      piVar1 = (int *)(local_1100 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1400211a0(&local_10f8,L"BorderDisabled");
      FUN_1401de0c0(local_1420,&local_10f8,param_1 + 0xc5f8);
      LOCK();
      piVar1 = (int *)(local_10f8 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      *(undefined4 *)(param_1 + 0xc5fc) = *(undefined4 *)(param_1 + 0xc600);
      FUN_1400211a0(&local_10f0,L"BorderPressed");
      FUN_1401de0c0(local_1420,&local_10f0,param_1 + 0xc5fc);
      LOCK();
      piVar1 = (int *)(local_10f0 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1400211a0(&local_10e8,L"Selection");
      FUN_1401de0c0(local_1420,&local_10e8,param_1 + 0xc634);
      LOCK();
      piVar1 = (int *)(local_10e8 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1400056d0(&local_1470);
      iVar8 = FUN_1401dba84(local_1420,L"BUTTON",&local_1470,0);
      if (iVar8 != 0) {
        FUN_1401db9a0(local_15c8,local_1470);
        FUN_1400211a0(local_10e0,L"GradientStartNormal");
        FUN_1401de0c0(local_15c8,local_10e0,param_1 + 0xc604);
        FUN_140005c30(local_10e0);
        FUN_1400211a0(local_10d8,L"GradientFinishNormal");
        FUN_1401de0c0(local_15c8,local_10d8,param_1 + 0xc608);
        FUN_140005c30(local_10d8);
        FUN_1400211a0(local_10d0,L"BtnBorderNormal");
        FUN_1401de0c0(local_15c8,local_10d0,param_1 + 0xc60c);
        FUN_140005c30(local_10d0);
        puVar14 = (undefined8 *)FUN_1401e3a5c(local_6c0,L"IDB_OFFICE2007_COMBOBOX_BTN");
        uVar16 = *puVar14;
        FUN_1400211a0(local_10c8,L"IMAGE");
        iVar8 = FUN_1401de168(local_15c8,local_10c8,param_1 + 0x2cf0,uVar16);
        FUN_140005c30(local_10c8);
        FUN_140005c30(local_6c0);
        if (iVar8 == 0) {
          FUN_1400211a0(local_10c0,L"GradientStartHighlighted");
          FUN_1401de0c0(local_15c8,local_10c0,param_1 + 0xc628);
          FUN_140005c30(local_10c0);
          FUN_1400211a0(local_10b8,L"GradientFinishHighlighted");
          FUN_1401de0c0(local_15c8,local_10b8,param_1 + 0xc62c);
          FUN_140005c30(local_10b8);
          FUN_1400211a0(local_10b0,L"GradientStartDisabled");
          FUN_1401de0c0(local_15c8,local_10b0,param_1 + 0xc610);
          FUN_140005c30(local_10b0);
          FUN_1400211a0(local_10a8,L"GradientFinishDisabled");
          FUN_1401de0c0(local_15c8,local_10a8,param_1 + 0xc614);
          FUN_140005c30(local_10a8);
          FUN_1400211a0(local_10a0,L"GradientStartPressed");
          FUN_1401de0c0(local_15c8,local_10a0,param_1 + 0xc61c);
          FUN_140005c30(local_10a0);
          FUN_1400211a0(local_1098,L"GradientFinishPressed");
          FUN_1401de0c0(local_15c8,local_1098,param_1 + 0xc620);
          FUN_140005c30(local_1098);
          FUN_1400211a0(local_1090,L"BtnBorderHighlighted");
          FUN_1401de0c0(local_15c8,local_1090,param_1 + 0xc630);
          FUN_140005c30(local_1090);
          FUN_1400211a0(local_1088,L"BtnBorderDisabled");
          FUN_1401de0c0(local_15c8,local_1088,param_1 + 0xc618);
          FUN_140005c30(local_1088);
          *(undefined4 *)(param_1 + 0xc624) = *(undefined4 *)(param_1 + 0xc630);
          FUN_1400211a0(local_1080,L"BtnBorderPressed");
          FUN_1401de0c0(local_15c8,local_1080,param_1 + 0xc624);
          FUN_140005c30(local_1080);
        }
        FUN_1401dba08(local_15c8);
      }
      LOCK();
      piVar1 = (int *)(local_1470 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1401dba08(local_1420);
    }
    *(undefined4 *)(param_1 + 0xc6e8) = *(undefined4 *)(param_1 + 0xc5e4);
    *(undefined4 *)(param_1 + 0xc6ec) = *(undefined4 *)(param_1 + 0xc5e8);
    *(undefined4 *)(param_1 + 0xc6f0) = *(undefined4 *)(param_1 + 0xc5ec);
    *(undefined4 *)(param_1 + 0xc6f4) = *(undefined4 *)(param_1 + 0xc5ec);
    *(undefined4 *)(param_1 + 0xc6f8) = *(undefined4 *)(param_1 + 0xc5f0);
    *(undefined4 *)(param_1 + 0xc704) = *(undefined4 *)(param_1 + 0xc60c);
    *(undefined4 *)(param_1 + 0xc728) = *(undefined4 *)(param_1 + 0xc630);
    *(undefined4 *)(param_1 + 0xc71c) = *(undefined4 *)(param_1 + 0xc624);
    *(undefined4 *)(param_1 + 0xc6fc) = *(undefined4 *)(param_1 + 0xc604);
    *(undefined4 *)(param_1 + 0xc700) = *(undefined4 *)(param_1 + 0xc608);
    *(undefined4 *)(param_1 + 0xc708) = *(undefined4 *)(param_1 + 0xc610);
    *(undefined4 *)(param_1 + 0xc70c) = *(undefined4 *)(param_1 + 0xc614);
    *(undefined4 *)(param_1 + 0xc720) = *(undefined4 *)(param_1 + 0xc628);
    *(undefined4 *)(param_1 + 0xc724) = *(undefined4 *)(param_1 + 0xc62c);
    *(undefined4 *)(param_1 + 0xc714) = *(undefined4 *)(param_1 + 0xc61c);
    *(undefined4 *)(param_1 + 0xc718) = *(undefined4 *)(param_1 + 0xc620);
    *(undefined4 *)(param_1 + 0x26c) = *(undefined4 *)(param_1 + 0x218);
    *(undefined4 *)(param_1 + 0x270) = *(undefined4 *)(param_1 + 0x218);
    iVar8 = FUN_1401dba84(local_1608,L"TASK",&local_1668,0);
    if (iVar8 != 0) {
      FUN_1401db9a0(local_b10,local_1668);
      FUN_1400211a0(&local_1078,L"GradientDark");
      FUN_1401de0c0(local_b10,&local_1078,(undefined4 *)(param_1 + 0x26c));
      LOCK();
      piVar1 = (int *)(local_1078 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1400211a0(&local_1070,L"GradientLight");
      FUN_1401de0c0(local_b10,&local_1070,(undefined4 *)(param_1 + 0x270));
      LOCK();
      piVar1 = (int *)(local_1070 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1400056d0(&local_1478);
      iVar8 = FUN_1401dba84(local_b10,L"GROUP",&local_1478,0);
      if (iVar8 != 0) {
        FUN_1401db9a0(local_a30,local_1478);
        FUN_1400056d0(&local_1578);
        iVar8 = FUN_1401dba84(local_a30,L"NORMAL",&local_1578,0);
        if (iVar8 != 0) {
          FUN_1401db9a0(local_658,local_1578);
          FUN_1400056d0(&local_1588);
          iVar8 = FUN_1401dba84(local_658,L"CAPTION",&local_1588,0);
          if (iVar8 != 0) {
            FUN_1401db9a0(local_1410,local_1588);
            FUN_1400211a0(local_1068,L"DarkNormal");
            FUN_1401de0c0(local_1410,local_1068,param_1 + 0x274);
            FUN_140005c30(local_1068);
            FUN_1400211a0(local_1060,L"LightNormal");
            FUN_1401de0c0(local_1410,local_1060,param_1 + 0x278);
            FUN_140005c30(local_1060);
            FUN_1400211a0(local_1058,L"DarkHighlighted");
            FUN_1401de0c0(local_1410,local_1058,param_1 + 0xc674);
            FUN_140005c30(local_1058);
            FUN_1400211a0(local_1050,L"LightHighlighted");
            FUN_1401de0c0(local_1410,local_1050,param_1 + 0xc678);
            FUN_140005c30(local_1050);
            FUN_1400211a0(local_1048,L"TextNormal");
            FUN_1401de0c0(local_1410,local_1048,param_1 + 0xc68c);
            FUN_140005c30(local_1048);
            FUN_1400211a0(local_1040,L"TextHighlighted");
            FUN_1401de0c0(local_1410,local_1040,param_1 + 0xc690);
            FUN_140005c30(local_1040);
            FUN_1401dba08(local_1410);
          }
          iVar8 = FUN_1401dba84(local_658,L"AREA",&local_1588,0);
          if (iVar8 != 0) {
            FUN_1401db9a0(local_668,local_1588);
            FUN_1400211a0(local_1038,L"DarkNormal");
            FUN_1401de0c0(local_668,local_1038,param_1 + 0x288);
            FUN_140005c30(local_1038);
            FUN_1400211a0(local_1030,L"LightNormal");
            FUN_1401de0c0(local_668,local_1030,param_1 + 0x284);
            FUN_140005c30(local_1030);
            FUN_1401dba08(local_668);
          }
          FUN_140005c30(&local_1588);
          FUN_1401dba08(local_658);
        }
        iVar8 = FUN_1401dba84(local_a30,L"SPECIAL",&local_1578,0);
        if (iVar8 != 0) {
          FUN_1401db9a0(local_638,local_1578);
          FUN_1400056d0(&local_1580);
          iVar8 = FUN_1401dba84(local_638,L"CAPTION",&local_1580,0);
          if (iVar8 != 0) {
            FUN_1401db9a0(local_1400,local_1580);
            FUN_1400211a0(local_1028,L"DarkNormal");
            FUN_1401de0c0(local_1400,local_1028,param_1 + 0x27c);
            FUN_140005c30(local_1028);
            FUN_1400211a0(local_1020,L"LightNormal");
            FUN_1401de0c0(local_1400,local_1020,param_1 + 0x280);
            FUN_140005c30(local_1020);
            FUN_1400211a0(local_1018,L"DarkHighlighted");
            FUN_1401de0c0(local_1400,local_1018,param_1 + 0xc67c);
            FUN_140005c30(local_1018);
            FUN_1400211a0(local_1010,L"LightHighlighted");
            FUN_1401de0c0(local_1400,local_1010,param_1 + 0xc680);
            FUN_140005c30(local_1010);
            FUN_1400211a0(local_1008,L"TextNormal");
            FUN_1401de0c0(local_1400,local_1008,param_1 + 0xc684);
            FUN_140005c30(local_1008);
            FUN_1400211a0(local_1000,L"TextHighlighted");
            FUN_1401de0c0(local_1400,local_1000,param_1 + 0xc688);
            FUN_140005c30(local_1000);
            FUN_1401dba08(local_1400);
          }
          iVar8 = FUN_1401dba84(local_638,L"AREA",&local_1580,0);
          if (iVar8 != 0) {
            FUN_1401db9a0(local_648,local_1580);
            FUN_1400211a0(local_ff8,L"DarkNormal");
            FUN_1401de0c0(local_648,local_ff8,param_1 + 0x290);
            FUN_140005c30(local_ff8);
            FUN_1400211a0(local_ff0,L"LightNormal");
            FUN_1401de0c0(local_648,local_ff0,param_1 + 0x28c);
            FUN_140005c30(local_ff0);
            FUN_1401dba08(local_648);
          }
          FUN_140005c30(&local_1580);
          FUN_1401dba08(local_638);
        }
        FUN_1400211a0(local_fe8,L"BORDER");
        iVar8 = FUN_1401de0c0(local_a30,local_fe8,(COLORREF *)(param_1 + 0x294));
        FUN_140005c30(local_fe8);
        if (iVar8 != 0) {
          CGdiObject::DeleteObject((CGdiObject *)(param_1 + 0x2b8));
          pHVar20 = CreatePen(0,1,*(COLORREF *)(param_1 + 0x294));
          Attach((CGdiObject *)(param_1 + 0x2b8),pHVar20);
        }
        FUN_140005c30(&local_1578);
        FUN_1401dba08(local_a30);
      }
      puVar14 = (undefined8 *)FUN_1401e3a5c(&local_6b8,L"IDB_OFFICE2007_TASKPANE_SCROLL_BTN");
      uVar16 = *puVar14;
      FUN_1400211a0(&local_fe0,L"SCROLL_BUTTON");
      FUN_1401de168(local_b10,&local_fe0,param_1 + 0x4af0,uVar16);
      LOCK();
      piVar1 = (int *)(local_fe0 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      LOCK();
      piVar1 = (int *)(local_6b8 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      LOCK();
      piVar1 = (int *)(local_1478 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1401dba08(local_b10);
    }
    iVar8 = FUN_1401dba84(local_1608,L"TABS",&local_1668,0);
    if (iVar8 != 0) {
      FUN_1401db9a0(local_b00,local_1668);
      FUN_1400211a0(&local_fd8,L"TextColorActive");
      FUN_1401de0c0(local_b00,&local_fd8,param_1 + 0xc69c);
      LOCK();
      piVar1 = (int *)(local_fd8 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1400211a0(&local_fd0,L"TextColorInactive");
      FUN_1401de0c0(local_b00,&local_fd0,param_1 + 0xc6a0);
      LOCK();
      piVar1 = (int *)(local_fd0 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1400056d0(&local_1570);
      iVar8 = FUN_1401dba84(local_b00,&DAT_14031331c,&local_1570,0);
      if (iVar8 != 0) {
        FUN_1401db9a0(local_5a8,local_1570);
        FUN_1400056d0(local_1480);
        iVar8 = FUN_1401dba84(local_5a8,L"BUTTON",local_1480,0);
        if (iVar8 != 0) {
          local_538 = 0;
          uStack_530 = 0;
          local_528 = 0;
          uStack_520 = 0;
          local_518 = 0;
          uStack_510 = 0;
          local_508 = 0;
          uStack_500 = 0;
          puVar14 = (undefined8 *)FUN_1401e3a5c(local_6b0,L"IDB_OFFICE2007_TAB_3D");
          local_1670 = &local_538;
          local_1678 = &local_528;
          FUN_14023fe3c(local_4b8,*puVar14,&local_508,&local_518);
          FUN_140005c30(local_6b0);
          iVar8 = FUN_1401dc544(local_1480,local_4b8);
          if (iVar8 != 0) {
            (*(code *)PTR__guard_dispatch_icall_1402e8838)(param_1 + 0x4cf0,local_4b8,0);
            (*(code *)PTR__guard_dispatch_icall_1402e8838)(param_1 + 0x4ef0,local_4b8,1);
          }
          FUN_14023ffd4(local_4b8);
        }
        FUN_140005c30(local_1480);
        FUN_1401dba08(local_5a8);
      }
      iVar8 = FUN_1401dba84(local_b00,L"FLAT",&local_1570,0);
      if (iVar8 != 0) {
        FUN_1401db9a0(local_1508,local_1570);
        FUN_1400056d0(&local_1488);
        iVar8 = FUN_1401dba84(local_1508,L"BUTTON",&local_1488,0);
        if (iVar8 != 0) {
          local_4f8 = 0;
          uStack_4f0 = 0;
          local_4e8 = 0;
          uStack_4e0 = 0;
          local_4d8 = 0;
          uStack_4d0 = 0;
          local_4c8 = 0;
          uStack_4c0 = 0;
          puVar14 = (undefined8 *)FUN_1401e3a5c(local_6a8,L"IDB_OFFICE2007_TAB_FLAT");
          local_1670 = &local_4f8;
          local_1678 = &local_4e8;
          FUN_14023fe3c(local_458,*puVar14,&local_4c8,&local_4d8);
          FUN_140005c30(local_6a8);
          iVar8 = FUN_1401dc544(&local_1488,local_458);
          if (iVar8 != 0) {
            (*(code *)PTR__guard_dispatch_icall_1402e8838)(param_1 + 0x50f0,local_458,0);
            (*(code *)PTR__guard_dispatch_icall_1402e8838)(param_1 + 0x52f0,local_458,1);
          }
          FUN_14023ffd4(local_458);
        }
        FUN_1400211a0(&local_fc8,L"Black");
        FUN_1401de0c0(local_1508,&local_fc8,param_1 + 0xc694);
        LOCK();
        piVar1 = (int *)(local_fc8 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400211a0(&local_fc0,L"Highlight");
        FUN_1401de0c0(local_1508,&local_fc0,param_1 + 0xc698);
        LOCK();
        piVar1 = (int *)(local_fc0 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400211a0(&local_fb8,L"BorderInnerNormal");
        iVar7 = FUN_1401de0c0(local_1508,&local_fb8,local_1650);
        LOCK();
        piVar1 = (int *)(local_fb8 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)
                    (*(undefined8 *)(local_fb8 + -0x18),local_fb8 + -0x18);
        }
        if (iVar7 != 0) {
          CGdiObject::DeleteObject((CGdiObject *)(param_1 + 0xc4f0));
          pHVar20 = CreatePen(0,1,local_1650[0]);
          Attach((CGdiObject *)(param_1 + 0xc4f0),pHVar20);
        }
        FUN_1400211a0(&local_fb0,L"BorderInnerActive");
        iVar7 = FUN_1401de0c0(local_1508,&local_fb0,local_1650);
        LOCK();
        piVar1 = (int *)(local_fb0 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)
                    (*(undefined8 *)(local_fb0 + -0x18),local_fb0 + -0x18);
        }
        if (iVar7 != 0) {
          CGdiObject::DeleteObject((CGdiObject *)(param_1 + 0xc500));
          pHVar20 = CreatePen(0,1,local_1650[0]);
          Attach((CGdiObject *)(param_1 + 0xc500),pHVar20);
        }
        FUN_1400211a0(&local_fa8,L"BorderOuterNormal");
        iVar7 = FUN_1401de0c0(local_1508,&local_fa8,local_1650);
        LOCK();
        piVar1 = (int *)(local_fa8 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)
                    (*(undefined8 *)(local_fa8 + -0x18),local_fa8 + -0x18);
        }
        if (iVar7 != 0) {
          CGdiObject::DeleteObject((CGdiObject *)(param_1 + 0xc510));
          pHVar20 = CreatePen(0,1,local_1650[0]);
          Attach((CGdiObject *)(param_1 + 0xc510),pHVar20);
        }
        FUN_1400211a0(&local_fa0,L"BorderOuterActive");
        iVar7 = FUN_1401de0c0(local_1508,&local_fa0,local_1650);
        LOCK();
        piVar1 = (int *)(local_fa0 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)
                    (*(undefined8 *)(local_fa0 + -0x18),local_fa0 + -0x18);
        }
        if (iVar7 != 0) {
          CGdiObject::DeleteObject((CGdiObject *)(param_1 + 0xc520));
          pHVar20 = CreatePen(0,1,local_1650[0]);
          Attach((CGdiObject *)(param_1 + 0xc520),pHVar20);
        }
        LOCK();
        piVar1 = (int *)(local_1488 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1401dba08(local_1508);
      }
      LOCK();
      piVar1 = (int *)(local_1570 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1401dba08(local_b00);
    }
    iVar8 = FUN_1401dba84(local_1608,L"HEADER",&local_1668,0);
    if (iVar8 != 0) {
      FUN_1401db9a0(local_1548,local_1668);
      FUN_1400211a0(&local_f98,L"NormalStart");
      FUN_1401de0c0(local_1548,&local_f98,param_1 + 0xc638);
      LOCK();
      piVar1 = (int *)(local_f98 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1400211a0(&local_f90,L"NormalFinish");
      FUN_1401de0c0(local_1548,&local_f90,param_1 + 0xc63c);
      LOCK();
      piVar1 = (int *)(local_f90 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1400211a0(&local_f88,L"NormalBorder");
      FUN_1401de0c0(local_1548,&local_f88,param_1 + 0xc640);
      LOCK();
      piVar1 = (int *)(local_f88 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1400211a0(&local_f80,L"HighlightedStart");
      FUN_1401de0c0(local_1548,&local_f80,param_1 + 0xc644);
      LOCK();
      piVar1 = (int *)(local_f80 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1400211a0(&local_f78,L"HighlightedFinish");
      FUN_1401de0c0(local_1548,&local_f78,param_1 + 0xc648);
      LOCK();
      piVar1 = (int *)(local_f78 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1400211a0(&local_f70,L"HighlightedBorder");
      FUN_1401de0c0(local_1548,&local_f70,param_1 + 0xc64c);
      LOCK();
      piVar1 = (int *)(local_f70 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1400211a0(&local_f68,L"PressedStart");
      FUN_1401de0c0(local_1548,&local_f68,param_1 + 0xc650);
      LOCK();
      piVar1 = (int *)(local_f68 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1400211a0(&local_f60,L"PressedFinish");
      FUN_1401de0c0(local_1548,&local_f60,param_1 + 0xc654);
      LOCK();
      piVar1 = (int *)(local_f60 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1400211a0(&local_f58,L"PressedBorder");
      FUN_1401de0c0(local_1548,&local_f58,param_1 + 0xc658);
      LOCK();
      piVar1 = (int *)(local_f58 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1401dba08(local_1548);
    }
    *(undefined4 *)(param_1 + 0xc6b4) = *(undefined4 *)(param_1 + 0xc5b4);
    *(undefined4 *)(param_1 + 0xc6b8) = *(undefined4 *)(param_1 + 0xc5b8);
    *(undefined4 *)(param_1 + 0xc6bc) = *(undefined4 *)(param_1 + 0xc5bc);
    *(undefined4 *)(param_1 + 0xc6c0) = *(undefined4 *)(param_1 + 0xc5c0);
    *(undefined4 *)(param_1 + 0xc6c4) = *(undefined4 *)(param_1 + 0xc5c4);
    *(undefined4 *)(param_1 + 0xc6c8) = *(undefined4 *)(param_1 + 0xc5c0);
    *(undefined4 *)(param_1 + 0xc6cc) = *(undefined4 *)(param_1 + 0xc5c4);
    if (DAT_140403360 == 0) {
      AFX_GLOBAL_DATA::Initialize((AFX_GLOBAL_DATA *)&DAT_140403360);
      DAT_140403360 = 1;
    }
    *(undefined4 *)(param_1 + 0xc6d8) = DAT_1404033d0;
    if (DAT_140403360 == 0) {
      AFX_GLOBAL_DATA::Initialize((AFX_GLOBAL_DATA *)&DAT_140403360);
      DAT_140403360 = 1;
    }
    uVar10 = DAT_1404033d8;
    *(undefined4 *)(param_1 + 0xc6e0) = DAT_1404033d8;
    *(undefined4 *)(param_1 + 0xc6e4) = uVar10;
    if (DAT_140403360 == 0) {
      AFX_GLOBAL_DATA::Initialize((AFX_GLOBAL_DATA *)&DAT_140403360);
      DAT_140403360 = 1;
    }
    *(undefined4 *)(param_1 + 0xc6dc) = DAT_140403388;
    iVar8 = FUN_1401dba84(local_1608,L"RIBBON",&local_1668,0);
    if (iVar8 != 0) {
      FUN_1401db9a0(local_1568,local_1668);
      lVar15 = FUN_140101490();
      if (lVar15 == 0) {
                    /* WARNING: Subroutine does not return */
        FUN_140005e10(0x80004005);
      }
      local_1658 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar15);
      local_1658 = local_1658 + 0x18;
      iVar8 = FUN_1401dba84(local_1568,L"CATEGORY",&local_1658,0);
      if (iVar8 != 0) {
        FUN_1401db9a0(local_13f0,local_1658);
        puVar14 = (undefined8 *)FUN_1401e3a5c(&local_6a0,L"IDB_OFFICE2007_RIBBON_CATEGORY_BACK");
        uVar16 = *puVar14;
        FUN_1400211a0(&local_f50,L"BACK");
        FUN_1401de168(local_13f0,&local_f50,param_1 + 0x5cf0,uVar16);
        LOCK();
        piVar1 = (int *)(local_f50 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_6a0 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400056d0(&local_1490);
        iVar8 = FUN_1401dba84(local_13f0,&DAT_1402fcd10,&local_1490,0);
        if (iVar8 != 0) {
          FUN_1401db9a0(local_af0,local_1490);
          puVar14 = (undefined8 *)FUN_1401e3a5c(local_698,L"IDB_OFFICE2007_RIBBON_CATEGORY_TAB");
          uVar16 = *puVar14;
          FUN_1400211a0(local_f48,L"BUTTON");
          FUN_1401de168(local_af0,local_f48,param_1 + 0x5ef0,uVar16);
          FUN_140005c30(local_f48);
          FUN_140005c30(local_698);
          FUN_1400211a0(local_f40,L"TextNormal");
          FUN_1401de0c0(local_af0,local_f40,param_1 + 0xc6b4);
          FUN_140005c30(local_f40);
          FUN_1400211a0(local_f38,L"TextHighlighted");
          FUN_1401de0c0(local_af0,local_f38,param_1 + 0xc6b8);
          FUN_140005c30(local_f38);
          FUN_1400211a0(local_f30,L"TextDisabled");
          FUN_1401de0c0(local_af0,local_f30,param_1 + 0xc6bc);
          FUN_140005c30(local_f30);
          FUN_1401dba08(local_af0);
        }
        puVar14 = (undefined8 *)FUN_1401e3a5c(&local_690,L"IDB_OFFICE2007_RIBBON_CATEGORY_TAB_SEP");
        uVar16 = *puVar14;
        FUN_1400211a0(&local_f28,L"TAB_SEPARATOR");
        FUN_1401de168(local_13f0,&local_f28,param_1 + 0x60f0,uVar16);
        LOCK();
        piVar1 = (int *)(local_f28 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_690 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        puVar14 = (undefined8 *)FUN_1401e3a5c(&local_688,L"IDB_OFFICE2007_RIBBON_BTN_PAGE_L");
        uVar16 = *puVar14;
        FUN_1400211a0(&local_f20,L"BUTTON_PAGE_L");
        FUN_1401de168(local_13f0,&local_f20,param_1 + 0x62f0,uVar16);
        LOCK();
        piVar1 = (int *)(local_f20 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_688 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        puVar14 = (undefined8 *)FUN_1401e3a5c(&local_680,L"IDB_OFFICE2007_RIBBON_BTN_PAGE_R");
        uVar16 = *puVar14;
        FUN_1400211a0(&local_f18,L"BUTTON_PAGE_R");
        FUN_1401de168(local_13f0,&local_f18,param_1 + 0x64f0,uVar16);
        LOCK();
        piVar1 = (int *)(local_f18 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_680 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_1490 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1401dba08(local_13f0);
      }
      iVar8 = FUN_1401dba84(local_1568,L"PANEL",&local_1658,0);
      if (iVar8 != 0) {
        FUN_1401db9a0(local_1528,local_1658);
        FUN_1400056d0(&local_1498);
        iVar8 = FUN_1401dba84(local_1528,L"BACK",&local_1498,0);
        if (iVar8 != 0) {
          FUN_1401db9a0(local_628,local_1498);
          puVar14 = (undefined8 *)FUN_1401e3a5c(local_9b0,L"IDB_OFFICE2007_RIBBON_PANEL_BACK_T");
          uVar16 = *puVar14;
          FUN_1400211a0(local_f10,&DAT_140310f48);
          FUN_1401de168(local_628,local_f10,param_1 + 0x66f0,uVar16);
          FUN_140005c30(local_f10);
          FUN_140005c30(local_9b0);
          puVar14 = (undefined8 *)FUN_1401e3a5c(local_9a8,L"IDB_OFFICE2007_RIBBON_PANEL_BACK_B");
          uVar16 = *puVar14;
          FUN_1400211a0(local_f08,L"BOTTOM");
          FUN_1401de168(local_628,local_f08,param_1 + 0x68f0,uVar16);
          FUN_140005c30(local_f08);
          FUN_140005c30(local_9a8);
          FUN_1401dba08(local_628);
        }
        LOCK();
        piVar1 = (int *)(local_1498 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400056d0(&local_1448);
        iVar8 = FUN_1401dba84(local_1528,L"CAPTION",&local_1448,0);
        if (iVar8 != 0) {
          FUN_1401db9a0(local_ae0,local_1448);
          puVar14 = (undefined8 *)FUN_1401e3a5c(local_9a0,L"IDB_OFFICE2007_RIBBON_BTN_LAUNCH");
          uVar16 = *puVar14;
          FUN_1400211a0(local_f00,L"LAUNCH_BTN");
          FUN_1401de168(local_ae0,local_f00,param_1 + 0x92f0,uVar16);
          FUN_140005c30(local_f00);
          FUN_140005c30(local_9a0);
          puVar14 = (undefined8 *)FUN_1401e3a5c(local_998,L"IDB_OFFICE2007_RIBBON_BTN_LAUNCH_ICON");
          uVar16 = *puVar14;
          FUN_1400211a0(local_ef8,L"LAUNCH_ICON");
          FUN_1401de594(local_ae0,local_ef8,param_1 + 0x1fc0,uVar16);
          FUN_140005c30(local_ef8);
          FUN_140005c30(local_998);
          FUN_1400211a0(local_ef0,L"TextNormal");
          FUN_1401de0c0(local_ae0,local_ef0,param_1 + 0xc6c8);
          FUN_140005c30(local_ef0);
          FUN_1400211a0(local_ee8,L"TextHighlighted");
          FUN_1401de0c0(local_ae0,local_ee8,param_1 + 0xc6cc);
          FUN_140005c30(local_ee8);
          lVar15 = FUN_140099f20();
          if (*(int *)(lVar15 + 0x2c0) == 0) {
            uVar10 = uVar9;
          }
          else {
            uVar10 = (int)*(undefined8 *)(lVar15 + 0x2b8);
          }
          FUN_14015f968(param_1 + 0x1fc0,uVar10);
          FUN_1401dba08(local_ae0);
        }
        LOCK();
        piVar1 = (int *)(local_1448 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        puVar14 = (undefined8 *)FUN_1401e3a5c(&local_990,L"IDB_OFFICE2007_RIBBON_PANEL_SEPARATOR");
        uVar16 = *puVar14;
        FUN_1400211a0(&local_ee0,L"SEPARATOR");
        FUN_1401de594(local_1528,&local_ee0,param_1 + 0x1e28,uVar16);
        LOCK();
        piVar1 = (int *)(local_ee0 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_990 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        puVar14 = (undefined8 *)FUN_1401e3a5c(&local_988,L"IDB_OFFICE2007_RIBBON_PANEL_QAT");
        uVar16 = *puVar14;
        FUN_1400211a0(&local_ed8,&DAT_1403139b0);
        FUN_1401de168(local_1528,&local_ed8,param_1 + 0x6af0,uVar16);
        LOCK();
        piVar1 = (int *)(local_ed8 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_988 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400056d0(&local_1428);
        iVar8 = FUN_1401dba84(local_1528,L"BUTTONS",&local_1428,0);
        if (iVar8 != 0) {
          FUN_1401db9a0(local_1640,local_1428);
          puVar14 = (undefined8 *)FUN_1401e3a5c(local_980,L"IDB_OFFICE2007_RIBBON_BTN_GROUP_F");
          uVar16 = *puVar14;
          FUN_1400211a0(local_ed0,L"BUTTON_GROUP_F");
          FUN_1401de168(local_1640,local_ed0,param_1 + 0x74f0,uVar16);
          FUN_140005c30(local_ed0);
          FUN_140005c30(local_980);
          puVar14 = (undefined8 *)FUN_1401e3a5c(local_978,L"IDB_OFFICE2007_RIBBON_BTN_GROUP_M");
          uVar16 = *puVar14;
          FUN_1400211a0(local_ec8,L"BUTTON_GROUP_M");
          FUN_1401de168(local_1640,local_ec8,param_1 + 0x76f0,uVar16);
          FUN_140005c30(local_ec8);
          FUN_140005c30(local_978);
          puVar14 = (undefined8 *)FUN_1401e3a5c(local_970,L"IDB_OFFICE2007_RIBBON_BTN_GROUP_L");
          uVar16 = *puVar14;
          FUN_1400211a0(local_ec0,L"BUTTON_GROUP_L");
          FUN_1401de168(local_1640,local_ec0,param_1 + 0x78f0,uVar16);
          FUN_140005c30(local_ec0);
          FUN_140005c30(local_970);
          puVar14 = (undefined8 *)FUN_1401e3a5c(local_968,L"IDB_OFFICE2007_RIBBON_BTN_GROUP_S");
          uVar16 = *puVar14;
          FUN_1400211a0(local_eb8,L"BUTTON_GROUP_S");
          FUN_1401de168(local_1640,local_eb8,param_1 + 0x72f0,uVar16);
          FUN_140005c30(local_eb8);
          FUN_140005c30(local_968);
          puVar14 = (undefined8 *)
                    FUN_1401e3a5c(local_960,L"IDB_OFFICE2007_RIBBON_BTN_GROUPMENU_F_C");
          uVar16 = *puVar14;
          FUN_1400211a0(local_eb0,L"BUTTON_GROUPMENU_F_C");
          FUN_1401de168(local_1640,local_eb0,param_1 + 0x7af0,uVar16);
          FUN_140005c30(local_eb0);
          FUN_140005c30(local_960);
          puVar14 = (undefined8 *)
                    FUN_1401e3a5c(local_768,L"IDB_OFFICE2007_RIBBON_BTN_GROUPMENU_F_M");
          uVar16 = *puVar14;
          FUN_1400211a0(local_ea8,L"BUTTON_GROUPMENU_F_M");
          FUN_1401de168(local_1640,local_ea8,param_1 + 0x7cf0,uVar16);
          FUN_140005c30(local_ea8);
          FUN_140005c30(local_768);
          puVar14 = (undefined8 *)
                    FUN_1401e3a5c(local_950,L"IDB_OFFICE2007_RIBBON_BTN_GROUPMENU_M_C");
          uVar16 = *puVar14;
          FUN_1400211a0(local_ea0,L"BUTTON_GROUPMENU_M_C");
          FUN_1401de168(local_1640,local_ea0,param_1 + 0x7ef0,uVar16);
          FUN_140005c30(local_ea0);
          FUN_140005c30(local_950);
          puVar14 = (undefined8 *)
                    FUN_1401e3a5c(local_948,L"IDB_OFFICE2007_RIBBON_BTN_GROUPMENU_M_M");
          uVar16 = *puVar14;
          FUN_1400211a0(local_e98,L"BUTTON_GROUPMENU_M_M");
          FUN_1401de168(local_1640,local_e98,param_1 + 0x80f0,uVar16);
          FUN_140005c30(local_e98);
          FUN_140005c30(local_948);
          puVar14 = (undefined8 *)
                    FUN_1401e3a5c(local_940,L"IDB_OFFICE2007_RIBBON_BTN_GROUPMENU_L_C");
          uVar16 = *puVar14;
          FUN_1400211a0(local_e90,L"BUTTON_GROUPMENU_L_C");
          FUN_1401de168(local_1640,local_e90,param_1 + 0x82f0,uVar16);
          FUN_140005c30(local_e90);
          FUN_140005c30(local_940);
          puVar14 = (undefined8 *)
                    FUN_1401e3a5c(local_938,L"IDB_OFFICE2007_RIBBON_BTN_GROUPMENU_L_M");
          uVar16 = *puVar14;
          FUN_1400211a0(local_e88,L"BUTTON_GROUPMENU_L_M");
          FUN_1401de168(local_1640,local_e88,param_1 + 0x84f0,uVar16);
          FUN_140005c30(local_e88);
          FUN_140005c30(local_938);
          puVar14 = (undefined8 *)FUN_1401e3a5c(local_930,L"IDB_OFFICE2007_RIBBON_BTN_NORMAL_S");
          uVar16 = *puVar14;
          FUN_1400211a0(local_e80,L"BUTTON_NORMAL_S");
          FUN_1401de168(local_1640,local_e80,param_1 + 0x86f0,uVar16);
          FUN_140005c30(local_e80);
          FUN_140005c30(local_930);
          puVar14 = (undefined8 *)FUN_1401e3a5c(local_928,L"IDB_OFFICE2007_RIBBON_BTN_NORMAL_B");
          uVar16 = *puVar14;
          FUN_1400211a0(local_e78,L"BUTTON_NORMAL_B");
          FUN_1401de168(local_1640,local_e78,param_1 + 0x88f0,uVar16);
          FUN_140005c30(local_e78);
          FUN_140005c30(local_928);
          puVar14 = (undefined8 *)FUN_1401e3a5c(local_920,L"IDB_OFFICE2007_RIBBON_BTN_DEFAULT");
          uVar16 = *puVar14;
          FUN_1400211a0(local_e70,L"BUTTON_DEFAULT");
          FUN_1401de168(local_1640,local_e70,param_1 + 0x96f0,uVar16);
          FUN_140005c30(local_e70);
          FUN_140005c30(local_920);
          puVar14 = (undefined8 *)FUN_1401e3a5c(local_918,L"IDB_OFFICE2007_RIBBON_BTN_DEFAULT_ICON")
          ;
          uVar16 = *puVar14;
          FUN_1400211a0(local_e68,L"BUTTON_DEFAULT_ICON");
          FUN_1401de168(local_1640,local_e68,param_1 + 0x98f0,uVar16);
          FUN_140005c30(local_e68);
          FUN_140005c30(local_918);
          puVar14 = (undefined8 *)
                    FUN_1401e3a5c(local_910,L"IDB_OFFICE2007_RIBBON_BTN_DEFAULT_IMAGE");
          uVar16 = *puVar14;
          FUN_1400211a0(local_e60,L"BUTTON_DEFAULT_IMAGE");
          FUN_1401de594(local_1640,local_e60,param_1 + 0x2158,uVar16);
          FUN_140005c30(local_e60);
          FUN_140005c30(local_910);
          puVar14 = (undefined8 *)FUN_1401e3a5c(local_908,L"IDB_OFFICE2007_RIBBON_BTN_DEFAULT_QAT");
          uVar16 = *puVar14;
          FUN_1400211a0(local_e58,L"BUTTON_DEFAULT_QAT");
          FUN_1401de168(local_1640,local_e58,param_1 + 0x9cf0,uVar16);
          FUN_140005c30(local_e58);
          FUN_140005c30(local_908);
          if (*(longlong *)(param_1 + 0x9d98) == 0) {
            puVar14 = (undefined8 *)
                      FUN_1401e3a5c(local_900,L"IDB_OFFICE2007_RIBBON_BTN_DEFAULT_QAT_ICON");
            uVar16 = *puVar14;
            FUN_1400211a0(local_e50,L"BUTTON_DEFAULT_QAT_ICON");
            FUN_1401de168(local_1640,local_e50,param_1 + 0x9af0,uVar16);
            FUN_140005c30(local_e50);
            FUN_140005c30(local_900);
          }
          puVar14 = (undefined8 *)FUN_1401e3a5c(local_8f8,L"IDB_OFFICE2007_RIBBON_BTN_MENU_H_C");
          uVar16 = *puVar14;
          FUN_1400211a0(local_e48,L"BUTTON_MENU_H_C");
          FUN_1401de168(local_1640,local_e48,param_1 + 0x8af0,uVar16);
          FUN_140005c30(local_e48);
          FUN_140005c30(local_8f8);
          puVar14 = (undefined8 *)FUN_1401e3a5c(local_8f0,L"IDB_OFFICE2007_RIBBON_BTN_MENU_H_M");
          uVar16 = *puVar14;
          FUN_1400211a0(local_e40,L"BUTTON_MENU_H_M");
          FUN_1401de168(local_1640,local_e40,param_1 + 0x8cf0,uVar16);
          FUN_140005c30(local_e40);
          FUN_140005c30(local_8f0);
          puVar14 = (undefined8 *)FUN_1401e3a5c(local_8e8,L"IDB_OFFICE2007_RIBBON_BTN_MENU_V_C");
          uVar16 = *puVar14;
          FUN_1400211a0(local_e38,L"BUTTON_MENU_V_C");
          FUN_1401de168(local_1640,local_e38,param_1 + 0x8ef0,uVar16);
          FUN_140005c30(local_e38);
          FUN_140005c30(local_8e8);
          puVar14 = (undefined8 *)FUN_1401e3a5c(local_8e0,L"IDB_OFFICE2007_RIBBON_BTN_MENU_V_M");
          uVar16 = *puVar14;
          FUN_1400211a0(local_e30,L"BUTTON_MENU_V_M");
          FUN_1401de168(local_1640,local_e30,param_1 + 0x90f0,uVar16);
          FUN_140005c30(local_e30);
          FUN_140005c30(local_8e0);
          puVar14 = (undefined8 *)FUN_1401e3a5c(local_8d8,L"IDB_OFFICE2007_RIBBON_BTN_CHECK");
          uVar16 = *puVar14;
          FUN_1400211a0(local_e28,L"BUTTON_CHECK");
          FUN_1401de168(local_1640,local_e28,param_1 + 0x9ef0,uVar16);
          FUN_140005c30(local_e28);
          FUN_140005c30(local_8d8);
          lVar15 = FUN_140099f20();
          if (*(int *)(lVar15 + 0x2c0) == 0) {
            uVar10 = uVar9;
          }
          else {
            uVar10 = (int)*(undefined8 *)(lVar15 + 0x2b8);
          }
          FUN_140241424(param_1 + 0x9ef0,uVar10);
          puVar14 = (undefined8 *)FUN_1401e3a5c(local_8d0,L"IDB_OFFICE2007_RIBBON_BTN_PALETTE_T");
          uVar16 = *puVar14;
          FUN_1400211a0(local_e20,L"BUTTON_PNL_T");
          FUN_1401de168(local_1640,local_e20,param_1 + 0xa0f0,uVar16);
          FUN_140005c30(local_e20);
          FUN_140005c30(local_8d0);
          puVar14 = (undefined8 *)FUN_1401e3a5c(local_8c8,L"IDB_OFFICE2007_RIBBON_BTN_PALETTE_M");
          uVar16 = *puVar14;
          FUN_1400211a0(local_e18,L"BUTTON_PNL_M");
          FUN_1401de168(local_1640,local_e18,param_1 + 0xa2f0,uVar16);
          FUN_140005c30(local_e18);
          FUN_140005c30(local_8c8);
          puVar14 = (undefined8 *)FUN_1401e3a5c(local_8c0,L"IDB_OFFICE2007_RIBBON_BTN_PALETTE_B");
          uVar16 = *puVar14;
          FUN_1400211a0(local_e10,L"BUTTON_PNL_B");
          FUN_1401de168(local_1640,local_e10,param_1 + 0xa4f0,uVar16);
          FUN_140005c30(local_e10);
          FUN_140005c30(local_8c0);
          FUN_1401dba08(local_1640);
        }
        LOCK();
        piVar1 = (int *)(local_1428 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400056d0(&local_14f0);
        iVar8 = FUN_1401dba84(local_1528,L"EDIT",&local_14f0,0);
        if (iVar8 != 0) {
          FUN_1401db9a0(local_1558,local_14f0);
          FUN_1400211a0(local_e08,L"Normal");
          FUN_1401de0c0(local_1558,local_e08,param_1 + 0xc6d8);
          FUN_140005c30(local_e08);
          FUN_1400211a0(local_e00,L"Highlighted");
          FUN_1401de0c0(local_1558,local_e00,param_1 + 0xc6e0);
          FUN_140005c30(local_e00);
          FUN_1400211a0(local_df8,L"Disabled");
          FUN_1401de0c0(local_1558,local_df8,param_1 + 0xc6dc);
          FUN_140005c30(local_df8);
          FUN_1400211a0(local_df0,L"Pressed");
          FUN_1401de0c0(local_1558,local_df0,param_1 + 0xc6e4);
          FUN_140005c30(local_df0);
          FUN_1400211a0(local_de8,L"BorderNormal");
          FUN_1401de0c0(local_1558,local_de8,param_1 + 0xc6e8);
          FUN_140005c30(local_de8);
          FUN_1400211a0(local_de0,L"BorderHighlighted");
          FUN_1401de0c0(local_1558,local_de0,param_1 + 0xc6f0);
          FUN_140005c30(local_de0);
          FUN_1400211a0(local_dd8,L"BorderDisabled");
          FUN_1401de0c0(local_1558,local_dd8,param_1 + 0xc6ec);
          FUN_140005c30(local_dd8);
          FUN_1400211a0(local_dd0,L"BorderPressed");
          FUN_1401de0c0(local_1558,local_dd0,param_1 + 0xc6f4);
          FUN_140005c30(local_dd0);
          FUN_1400211a0(local_dc8,L"Selection");
          FUN_1401de0c0(local_1558,local_dc8,param_1 + 0xc6f8);
          FUN_140005c30(local_dc8);
          FUN_1400056d0(&local_14f8);
          iVar8 = FUN_1401dba84(local_1558,L"BUTTON",&local_14f8,0);
          if (iVar8 != 0) {
            FUN_1401db9a0(local_15d8,local_14f8);
            FUN_1400211a0(local_dc0,L"GradientStartNormal");
            FUN_1401de0c0(local_15d8,local_dc0,param_1 + 0xc6fc);
            FUN_140005c30(local_dc0);
            FUN_1400211a0(local_db8,L"GradientFinishNormal");
            FUN_1401de0c0(local_15d8,local_db8,param_1 + 0xc700);
            FUN_140005c30(local_db8);
            FUN_1400211a0(local_db0,L"BtnBorderNormal");
            FUN_1401de0c0(local_15d8,local_db0,param_1 + 0xc704);
            FUN_140005c30(local_db0);
            puVar14 = (undefined8 *)FUN_1401e3a5c(local_8b8,L"IDB_OFFICE2007_COMBOBOX_BTN");
            uVar16 = *puVar14;
            FUN_1400211a0(local_da8,L"IMAGE");
            iVar8 = FUN_1401de168(local_15d8,local_da8,param_1 + 0xbcf0,uVar16);
            FUN_140005c30(local_da8);
            FUN_140005c30(local_8b8);
            if (iVar8 == 0) {
              FUN_1400211a0(local_da0,L"GradientStartHighlighted");
              FUN_1401de0c0(local_15d8,local_da0,param_1 + 0xc720);
              FUN_140005c30(local_da0);
              FUN_1400211a0(local_d98,L"GradientFinishHighlighted");
              FUN_1401de0c0(local_15d8,local_d98,param_1 + 0xc724);
              FUN_140005c30(local_d98);
              FUN_1400211a0(local_d90,L"GradientStartDisabled");
              FUN_1401de0c0(local_15d8,local_d90,param_1 + 0xc708);
              FUN_140005c30(local_d90);
              FUN_1400211a0(local_d88,L"GradientFinishDisabled");
              FUN_1401de0c0(local_15d8,local_d88,param_1 + 0xc70c);
              FUN_140005c30(local_d88);
              FUN_1400211a0(local_d80,L"GradientStartPressed");
              FUN_1401de0c0(local_15d8,local_d80,param_1 + 0xc714);
              FUN_140005c30(local_d80);
              FUN_1400211a0(local_d78,L"GradientFinishPressed");
              FUN_1401de0c0(local_15d8,local_d78,param_1 + 0xc718);
              FUN_140005c30(local_d78);
              FUN_1400211a0(local_d70,L"BtnBorderHighlighted");
              FUN_1401de0c0(local_15d8,local_d70,param_1 + 0xc728);
              FUN_140005c30(local_d70);
              FUN_1400211a0(local_d68,L"BtnBorderDisabled");
              FUN_1401de0c0(local_15d8,local_d68,param_1 + 0xc710);
              FUN_140005c30(local_d68);
              *(undefined4 *)(param_1 + 0xc71c) = *(undefined4 *)(param_1 + 0xc728);
              FUN_1400211a0(local_d60,L"BtnBorderPressed");
              FUN_1401de0c0(local_15d8,local_d60,param_1 + 0xc71c);
              FUN_140005c30(local_d60);
            }
            FUN_1401dba08(local_15d8);
          }
          FUN_140005c30(&local_14f8);
          FUN_1401dba08(local_1558);
        }
        LOCK();
        piVar1 = (int *)(local_14f0 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400211a0(&local_d58,L"TextNormal");
        FUN_1401de0c0(local_1528,&local_d58,param_1 + 0xc6c0);
        LOCK();
        piVar1 = (int *)(local_d58 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400211a0(&local_d50,L"TextHighlighted");
        FUN_1401de0c0(local_1528,&local_d50,param_1 + 0xc6c4);
        LOCK();
        piVar1 = (int *)(local_d50 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1401dba08(local_1528);
      }
      iVar8 = FUN_1401dba84(local_1568,L"CONTEXT",&local_1658,0);
      if (iVar8 != 0) {
        FUN_1401db9a0(local_a10,local_1658);
        FUN_1400056d0(&local_14c0);
        iVar8 = FUN_1401dba84(local_a10,L"CATEGORY",&local_14c0,0);
        if (iVar8 != 0) {
          FUN_1401db9a0(local_ad0,local_14c0);
          FUN_14023ff08(local_2d8);
          FUN_14023ff08(local_338);
          FUN_14023ff08(local_398);
          FUN_14023ff08(local_3f8);
          local_1594 = *(undefined4 *)(param_1 + 0xc6b4);
          local_1590 = *(undefined4 *)(param_1 + 0xc6b8);
          local_158c = local_1594;
          FUN_1400211a0(local_d48,L"BACK");
          FUN_1401de224(local_ad0,local_d48,local_2d8);
          FUN_140005c30(local_d48);
          FUN_1400056d0(&local_14e0);
          iVar8 = FUN_1401dba84(local_ad0,&DAT_1402fcd10,&local_14e0,0);
          if (iVar8 != 0) {
            FUN_1401db9a0(local_a20,local_14e0);
            FUN_1400211a0(local_d40,L"BUTTON");
            FUN_1401de224(local_a20,local_d40,local_398);
            FUN_140005c30(local_d40);
            FUN_1400211a0(local_d38,L"TextNormal");
            FUN_1401de0c0(local_a20,local_d38,&local_1594);
            FUN_140005c30(local_d38);
            FUN_1400211a0(local_d30,L"TextHighlighted");
            FUN_1401de0c0(local_a20,local_d30,&local_1590);
            FUN_140005c30(local_d30);
            FUN_1401dba08(local_a20);
          }
          FUN_1400056d0(&local_14e8);
          iVar8 = FUN_1401dba84(local_ad0,L"CAPTION",&local_14e8,0);
          if (iVar8 != 0) {
            FUN_1401db9a0(local_618,local_14e8);
            FUN_1400211a0(local_d28,L"BACK");
            FUN_1401de224(local_618,local_d28,local_338);
            FUN_140005c30(local_d28);
            FUN_1400211a0(local_d20,L"TextNormal");
            FUN_1401de0c0(local_618,local_d20,&local_158c);
            FUN_140005c30(local_d20);
            FUN_1401dba08(local_618);
          }
          FUN_1400211a0(local_d18,L"BUTTON_DEFAULT");
          FUN_1401de224(local_ad0,local_d18,local_3f8);
          FUN_140005c30(local_d18);
          FUN_1401e3a5c(local_78,L"IDB_OFFICE2007_RIBBON_CONTEXT_R_");
          FUN_1401e3a5c(local_70,L"IDB_OFFICE2007_RIBBON_CONTEXT_O_");
          FUN_1401e3a5c(local_68,L"IDB_OFFICE2007_RIBBON_CONTEXT_Y_");
          FUN_1401e3a5c(local_60,L"IDB_OFFICE2007_RIBBON_CONTEXT_G_");
          FUN_1401e3a5c(local_58,L"IDB_OFFICE2007_RIBBON_CONTEXT_B_");
          FUN_1401e3a5c(local_50,L"IDB_OFFICE2007_RIBBON_CONTEXT_I_");
          FUN_1401e3a5c(local_48,L"IDB_OFFICE2007_RIBBON_CONTEXT_V_");
          puVar25 = local_78;
          lVar15 = param_1 + 0xcb78;
          lVar13 = 7;
          do {
            lVar24 = lVar13;
            uVar16 = FUN_140039530(&local_8b0,puVar25,L"BTN_DEFAULT");
            FUN_14002b8e0(local_3f0,uVar16);
            LOCK();
            piVar1 = (int *)(local_8b0 + -8);
            iVar8 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar8 + -1 < 1) {
              (*(code *)PTR__guard_dispatch_icall_1402e8838)();
            }
            uVar16 = FUN_140039530(&local_8a8,puVar25,L"CATEGORY_TAB");
            FUN_14002b8e0(local_390,uVar16);
            LOCK();
            piVar1 = (int *)(local_8a8 + -8);
            iVar8 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar8 + -1 < 1) {
              (*(code *)PTR__guard_dispatch_icall_1402e8838)();
            }
            uVar16 = FUN_140039530(&local_8a0,puVar25,L"CATEGORY_CAPTION");
            FUN_14002b8e0(local_330,uVar16);
            LOCK();
            piVar1 = (int *)(local_8a0 + -8);
            iVar8 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar8 + -1 < 1) {
              (*(code *)PTR__guard_dispatch_icall_1402e8838)();
            }
            uVar16 = FUN_140039530(&local_898,puVar25,L"CATEGORY_BACK");
            FUN_14002b8e0(local_2d0,uVar16);
            LOCK();
            piVar1 = (int *)(local_898 + -8);
            iVar8 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar8 + -1 < 1) {
              (*(code *)PTR__guard_dispatch_icall_1402e8838)();
            }
            (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar15 + 0x200,local_3f8,0);
            (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar15 + -0x400,local_338,0);
            (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar15,local_398,0);
            (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar15 + -0x200,local_2d8,0);
            *(undefined4 *)(lVar15 + 0x404) = local_1594;
            *(undefined4 *)(lVar15 + 0x408) = local_1590;
            *(undefined4 *)(lVar15 + 0x400) = local_158c;
            puVar25 = puVar25 + 8;
            lVar15 = lVar15 + 0x8c0;
            lVar13 = lVar24 + -1;
          } while (lVar13 != 0);
          iVar8 = (int)lVar24;
          _eh_vector_destructor_iterator_
                    (local_78,(ulonglong)(iVar8 + 7),(ulonglong)(iVar8 + 6),FUN_140005c30);
          LOCK();
          piVar1 = (int *)(local_14e8 + -8);
          iVar8 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar8 + -1 < 1) {
            (*(code *)PTR__guard_dispatch_icall_1402e8838)();
          }
          LOCK();
          piVar1 = (int *)(local_14e0 + -8);
          iVar8 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar8 + -1 < 1) {
            (*(code *)PTR__guard_dispatch_icall_1402e8838)();
          }
          FUN_14023ffd4(local_3f8);
          FUN_14023ffd4(local_398);
          FUN_14023ffd4(local_338);
          FUN_14023ffd4(local_2d8);
          FUN_1401dba08(local_ad0);
        }
        lVar15 = FUN_140101490();
        if (lVar15 == 0) {
                    /* WARNING: Subroutine does not return */
          FUN_140005e10(0x80004005);
        }
        local_14c8 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar15);
        local_14c8 = local_14c8 + 0x18;
        iVar8 = FUN_1401dba84(local_a10,L"PANEL",&local_14c8,0);
        if (iVar8 != 0) {
          FUN_1401db9a0(local_ac0,local_14c8);
          FUN_1400056d0(&local_14d0);
          iVar8 = FUN_1401dba84(local_ac0,L"BACK",&local_14d0,0);
          if (iVar8 != 0) {
            FUN_1401db9a0(local_608,local_14d0);
            puVar14 = (undefined8 *)
                      FUN_1401e3a5c(local_890,L"IDB_OFFICE2007_RIBBON_CONTEXT_PANEL_BACK_T");
            uVar16 = *puVar14;
            FUN_1400211a0(local_d10,&DAT_140310f48);
            FUN_1401de168(local_608,local_d10,param_1 + 0xbef0,uVar16);
            FUN_140005c30(local_d10);
            FUN_140005c30(local_890);
            puVar14 = (undefined8 *)
                      FUN_1401e3a5c(local_888,L"IDB_OFFICE2007_RIBBON_CONTEXT_PANEL_BACK_B");
            uVar16 = *puVar14;
            FUN_1400211a0(local_d08,L"BOTTOM");
            FUN_1401de168(local_608,local_d08,param_1 + 0xc0f0,uVar16);
            FUN_140005c30(local_d08);
            FUN_140005c30(local_888);
            FUN_1401dba08(local_608);
          }
          FUN_1400056d0(&local_14d8);
          iVar8 = FUN_1401dba84(local_ac0,L"CAPTION",&local_14d8,0);
          if (iVar8 != 0) {
            FUN_1401db9a0(local_5f8,local_14d8);
            FUN_1400211a0(local_d00,L"TextNormal");
            FUN_1401de0c0(local_5f8,local_d00,param_1 + 0xc734);
            FUN_140005c30(local_d00);
            FUN_1400211a0(local_cf8,L"TextHighlighted");
            FUN_1401de0c0(local_5f8,local_cf8,param_1 + 51000);
            FUN_140005c30(local_cf8);
            FUN_1401dba08(local_5f8);
          }
          FUN_1400211a0(&local_cf0,L"TextNormal");
          FUN_1401de0c0(local_ac0,&local_cf0,param_1 + 0xc72c);
          LOCK();
          piVar1 = (int *)(local_cf0 + -8);
          iVar8 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar8 + -1 < 1) {
            (*(code *)PTR__guard_dispatch_icall_1402e8838)();
          }
          FUN_1400211a0(&local_ce8,L"TextHighlighted");
          FUN_1401de0c0(local_ac0,&local_ce8,param_1 + 0xc730);
          LOCK();
          piVar1 = (int *)(local_ce8 + -8);
          iVar8 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar8 + -1 < 1) {
            (*(code *)PTR__guard_dispatch_icall_1402e8838)();
          }
          LOCK();
          piVar1 = (int *)(local_14d8 + -8);
          iVar8 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar8 + -1 < 1) {
            (*(code *)PTR__guard_dispatch_icall_1402e8838)();
          }
          LOCK();
          piVar1 = (int *)(local_14d0 + -8);
          iVar8 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar8 + -1 < 1) {
            (*(code *)PTR__guard_dispatch_icall_1402e8838)();
          }
          FUN_1401dba08(local_ac0);
        }
        puVar14 = (undefined8 *)FUN_1401e3a5c(&local_880,L"IDB_OFFICE2007_RIBBON_CONTEXT_SEPARATOR")
        ;
        uVar16 = *puVar14;
        FUN_1400211a0(&local_ce0,L"SEPARATOR");
        FUN_1401de168(local_a10,&local_ce0,param_1 + 0xc2f0,uVar16);
        LOCK();
        piVar1 = (int *)(local_ce0 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_880 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_14c8 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_14c0 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1401dba08(local_a10);
      }
      puVar14 = (undefined8 *)FUN_1401e3a5c(&local_878,L"IDB_OFFICE2007_RIBBON_BTN_MAIN");
      uVar16 = *puVar14;
      FUN_1400211a0(&local_cd8,L"MAIN_BUTTON");
      FUN_1401de168(local_1568,&local_cd8,param_1 + 0x94f0,uVar16);
      LOCK();
      piVar1 = (int *)(local_cd8 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      LOCK();
      piVar1 = (int *)(local_878 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      if (*(longlong *)(param_1 + 0x9598) != 0) {
        if (DAT_140403360 == 0) {
          AFX_GLOBAL_DATA::Initialize((AFX_GLOBAL_DATA *)&DAT_140403360);
          DAT_140403360 = 1;
        }
        if (DAT_140403620 == 0) {
          uVar10 = uVar9;
        }
        else {
          uVar10 = (int)DAT_140403618;
        }
        FUN_140241424(param_1 + 0x94f0,uVar10);
      }
      iVar8 = FUN_1401dba84(local_1568,L"MAIN",&local_1658,0);
      if (iVar8 != 0) {
        FUN_1401db9a0(local_a00,local_1658);
        puVar14 = (undefined8 *)FUN_1401e3a5c(&local_870,L"IDB_OFFICE2007_RIBBON_PANEL_MAIN");
        uVar16 = *puVar14;
        FUN_1400211a0(&local_cd0,L"BACK");
        FUN_1401de168(local_a00,&local_cd0,param_1 + 0x6cf0,uVar16);
        LOCK();
        piVar1 = (int *)(local_cd0 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_870 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        puVar14 = (undefined8 *)FUN_1401e3a5c(&local_868,L"IDB_OFFICE2007_RIBBON_PANEL_MAIN_BORDER")
        ;
        uVar16 = *puVar14;
        FUN_1400211a0(&local_cc8,L"BORDER");
        FUN_1401de168(local_a00,&local_cc8,param_1 + 0x6ef0,uVar16);
        LOCK();
        piVar1 = (int *)(local_cc8 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_868 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        puVar14 = (undefined8 *)FUN_1401e3a5c(&local_860,L"IDB_OFFICE2007_RIBBON_BTN_PANEL_MAIN");
        uVar16 = *puVar14;
        FUN_1400211a0(&local_cc0,L"BUTTON");
        FUN_1401de168(local_a00,&local_cc0,param_1 + 0x70f0,uVar16);
        LOCK();
        piVar1 = (int *)(local_cc0 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_860 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1401dba08(local_a00);
      }
      iVar8 = FUN_1401dba84(local_1568,L"CAPTION",&local_1658,0);
      if (iVar8 != 0) {
        FUN_1401db9a0(local_5e8,local_1658);
        puVar14 = (undefined8 *)FUN_1401e3a5c(&local_858,L"IDB_OFFICE2007_RIBBON_CAPTION_QA");
        uVar16 = *puVar14;
        FUN_1400211a0(&local_cb8,&DAT_140314af4);
        FUN_1401de168(local_5e8,&local_cb8,param_1 + 0x58f0,uVar16);
        LOCK();
        piVar1 = (int *)(local_cb8 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_858 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        puVar14 = (undefined8 *)FUN_1401e3a5c(&local_850,L"IDB_OFFICE2007_RIBBON_CAPTION_QA_GLASS");
        uVar16 = *puVar14;
        FUN_1400211a0(&local_cb0,L"QA_GLASS");
        FUN_1401de168(local_5e8,&local_cb0,param_1 + 0x5af0,uVar16);
        LOCK();
        piVar1 = (int *)(local_cb0 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_850 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1401dba08(local_5e8);
      }
      iVar8 = FUN_1401dba84(local_1568,L"STATUS",&local_1658,0);
      if (iVar8 != 0) {
        FUN_1401db9a0(local_9e0,local_1658);
        puVar14 = (undefined8 *)FUN_1401e3a5c(&local_848,L"IDB_OFFICE2007_RIBBON_BTN_STATUS_PANE");
        uVar16 = *puVar14;
        FUN_1400211a0(&local_ca8,L"PANE_BUTTON");
        FUN_1401de168(local_9e0,&local_ca8,param_1 + 0xa6f0,uVar16);
        LOCK();
        piVar1 = (int *)(local_ca8 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_848 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400056d0(&local_14b0);
        iVar8 = FUN_1401dba84(local_9e0,L"SLIDER",&local_14b0,0);
        if (iVar8 != 0) {
          FUN_1401db9a0(local_9f0,local_14b0);
          puVar14 = (undefined8 *)FUN_1401e3a5c(&local_840,L"IDB_OFFICE2007_RIBBON_SLIDER_THUMB");
          uVar16 = *puVar14;
          FUN_1400211a0(&local_ca0,L"THUMB");
          FUN_1401de168(local_9f0,&local_ca0,param_1 + 0xa8f0,uVar16);
          LOCK();
          piVar1 = (int *)(local_ca0 + -8);
          iVar8 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar8 + -1 < 1) {
            (*(code *)PTR__guard_dispatch_icall_1402e8838)();
          }
          LOCK();
          piVar1 = (int *)(local_840 + -8);
          iVar8 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar8 + -1 < 1) {
            (*(code *)PTR__guard_dispatch_icall_1402e8838)();
          }
          puVar14 = (undefined8 *)FUN_1401e3a5c(&local_838,L"IDB_OFFICE2007_RIBBON_SLIDER_BTN_PLUS")
          ;
          uVar16 = *puVar14;
          FUN_1400211a0(&local_c98,L"PLUS");
          FUN_1401de168(local_9f0,&local_c98,param_1 + 0xaaf0,uVar16);
          LOCK();
          piVar1 = (int *)(local_c98 + -8);
          iVar8 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar8 + -1 < 1) {
            (*(code *)PTR__guard_dispatch_icall_1402e8838)();
          }
          LOCK();
          piVar1 = (int *)(local_838 + -8);
          iVar8 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar8 + -1 < 1) {
            (*(code *)PTR__guard_dispatch_icall_1402e8838)();
          }
          puVar14 = (undefined8 *)
                    FUN_1401e3a5c(&local_830,L"IDB_OFFICE2007_RIBBON_SLIDER_BTN_MINUS");
          uVar16 = *puVar14;
          FUN_1400211a0(&local_c90,L"MINUS");
          FUN_1401de168(local_9f0,&local_c90,param_1 + 0xacf0,uVar16);
          LOCK();
          piVar1 = (int *)(local_c90 + -8);
          iVar8 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar8 + -1 < 1) {
            (*(code *)PTR__guard_dispatch_icall_1402e8838)();
          }
          LOCK();
          piVar1 = (int *)(local_830 + -8);
          iVar8 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar8 + -1 < 1) {
            (*(code *)PTR__guard_dispatch_icall_1402e8838)();
          }
          if (DAT_140403360 == 0) {
            AFX_GLOBAL_DATA::Initialize((AFX_GLOBAL_DATA *)&DAT_140403360);
            DAT_140403360 = 1;
          }
          if (DAT_140403620 == 0) {
            uVar10 = uVar9;
          }
          else {
            uVar10 = (int)DAT_140403618;
          }
          FUN_140241424(param_1 + 0xa8f0,uVar10);
          if (DAT_140403360 == 0) {
            AFX_GLOBAL_DATA::Initialize((AFX_GLOBAL_DATA *)&DAT_140403360);
            DAT_140403360 = 1;
          }
          if (DAT_140403620 == 0) {
            uVar10 = uVar9;
          }
          else {
            uVar10 = (int)DAT_140403618;
          }
          FUN_140241424(param_1 + 0xacf0,uVar10);
          if (DAT_140403360 == 0) {
            AFX_GLOBAL_DATA::Initialize((AFX_GLOBAL_DATA *)&DAT_140403360);
            DAT_140403360 = 1;
          }
          if (DAT_140403620 != 0) {
            uVar9 = (undefined4)DAT_140403618;
          }
          FUN_140241424(param_1 + 0xaaf0,uVar9);
          FUN_1401dba08(local_9f0);
        }
        FUN_1400056d0(&local_14b8);
        iVar8 = FUN_1401dba84(local_9e0,L"PROGRESS",&local_14b8,0);
        if (iVar8 != 0) {
          FUN_1401db9a0(local_ab0,local_14b8);
          puVar14 = (undefined8 *)FUN_1401e3a5c(&local_828,L"IDB_OFFICE2007_RIBBON_PROGRESS_BACK");
          uVar16 = *puVar14;
          FUN_1400211a0(&local_c88,L"BACK");
          FUN_1401de168(local_ab0,&local_c88,param_1 + 0xaef0,uVar16);
          LOCK();
          piVar1 = (int *)(local_c88 + -8);
          iVar8 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar8 + -1 < 1) {
            (*(code *)PTR__guard_dispatch_icall_1402e8838)();
          }
          LOCK();
          piVar1 = (int *)(local_828 + -8);
          iVar8 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar8 + -1 < 1) {
            (*(code *)PTR__guard_dispatch_icall_1402e8838)();
          }
          puVar14 = (undefined8 *)FUN_1401e3a5c(&local_820,L"IDB_OFFICE2007_RIBBON_PROGRESS_NORMAL")
          ;
          uVar16 = *puVar14;
          FUN_1400211a0(&local_c80,L"NORMAL");
          FUN_1401de168(local_ab0,&local_c80,param_1 + 0xb0f0,uVar16);
          LOCK();
          piVar1 = (int *)(local_c80 + -8);
          iVar8 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar8 + -1 < 1) {
            (*(code *)PTR__guard_dispatch_icall_1402e8838)();
          }
          LOCK();
          piVar1 = (int *)(local_820 + -8);
          iVar8 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar8 + -1 < 1) {
            (*(code *)PTR__guard_dispatch_icall_1402e8838)();
          }
          puVar14 = (undefined8 *)
                    FUN_1401e3a5c(&local_818,L"IDB_OFFICE2007_RIBBON_PROGRESS_NORMAL_EXT");
          uVar16 = *puVar14;
          FUN_1400211a0(&local_c78,L"NORMAL_EXT");
          FUN_1401de168(local_ab0,&local_c78,param_1 + 0xb2f0,uVar16);
          LOCK();
          piVar1 = (int *)(local_c78 + -8);
          iVar8 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar8 + -1 < 1) {
            (*(code *)PTR__guard_dispatch_icall_1402e8838)();
          }
          LOCK();
          piVar1 = (int *)(local_818 + -8);
          iVar8 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar8 + -1 < 1) {
            (*(code *)PTR__guard_dispatch_icall_1402e8838)();
          }
          puVar14 = (undefined8 *)
                    FUN_1401e3a5c(&local_810,L"IDB_OFFICE2007_RIBBON_PROGRESS_INFINITY");
          uVar16 = *puVar14;
          FUN_1400211a0(&local_c70,L"INFINITY");
          FUN_1401de168(local_ab0,&local_c70,param_1 + 0xb4f0,uVar16);
          LOCK();
          piVar1 = (int *)(local_c70 + -8);
          iVar8 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar8 + -1 < 1) {
            (*(code *)PTR__guard_dispatch_icall_1402e8838)();
          }
          LOCK();
          piVar1 = (int *)(local_810 + -8);
          iVar8 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar8 + -1 < 1) {
            (*(code *)PTR__guard_dispatch_icall_1402e8838)();
          }
          FUN_1401dba08(local_ab0);
        }
        LOCK();
        piVar1 = (int *)(local_14b8 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_14b0 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1401dba08(local_9e0);
      }
      iVar8 = FUN_1401dba84(local_1568,L"BORDERS",&local_1658,0);
      if (iVar8 != 0) {
        FUN_1401db9a0(local_5d8,local_1658);
        puVar14 = (undefined8 *)FUN_1401e3a5c(&local_808,L"IDB_OFFICE2007_RIBBON_BORDER_QAT");
        uVar16 = *puVar14;
        FUN_1400211a0(&local_c68,&DAT_1403139b0);
        FUN_1401de168(local_5d8,&local_c68,param_1 + 0xb6f0,uVar16);
        LOCK();
        piVar1 = (int *)(local_c68 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_808 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        puVar14 = (undefined8 *)FUN_1401e3a5c(&local_800,L"IDB_OFFICE2007_RIBBON_BORDER_FLOATY");
        uVar16 = *puVar14;
        FUN_1400211a0(&local_c60,L"FLOATY");
        FUN_1401de168(local_5d8,&local_c60,param_1 + 0xb8f0,uVar16);
        LOCK();
        piVar1 = (int *)(local_c60 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_800 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1401dba08(local_5d8);
      }
      iVar8 = FUN_1401dba84(local_1568,L"KEYTIP",&local_1658,0);
      if (iVar8 != 0) {
        FUN_1401db9a0(local_9d0,local_1658);
        puVar14 = (undefined8 *)FUN_1401e3a5c(&local_7f8,L"IDB_OFFICE2007_RIBBON_KEYTIP_BACK");
        uVar16 = *puVar14;
        FUN_1400211a0(&local_c58,L"BACK");
        FUN_1401de168(local_9d0,&local_c58,param_1 + 0xbaf0,uVar16);
        LOCK();
        piVar1 = (int *)(local_c58 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_7f8 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400211a0(&local_c50,L"TextNormal");
        pDVar4 = (DWORD *)(param_1 + 0xc6d0);
        FUN_1401de0c0(local_9d0,&local_c50,pDVar4);
        LOCK();
        piVar1 = (int *)(local_c50 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        if (*pDVar4 == 0xffffffff) {
          if ((*(int *)(param_1 + 0x2fc) == 0) ||
             (DVar12 = *(DWORD *)(param_1 + 0x10a68), DVar12 == 0xffffffff)) {
            bVar6 = true;
            DVar12 = GetSysColor(0x17);
          }
          *pDVar4 = DVar12;
        }
        FUN_1400211a0(&local_c48,L"TextDisabled");
        piVar5 = (int *)(param_1 + 0xc6d4);
        FUN_1401de0c0(local_9d0,&local_c48,piVar5);
        LOCK();
        piVar1 = (int *)(local_c48 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        if (*piVar5 == -1) {
          lVar15 = FUN_140099f20();
          if (bVar6) {
            *piVar5 = *(int *)(lVar15 + 0x44);
          }
          else {
            iVar8 = FUN_140204968(*(undefined4 *)(param_1 + 0xc6d0),*(undefined4 *)(lVar15 + 0x78),
                                  0x32);
            *piVar5 = iVar8;
          }
        }
        FUN_1401dba08(local_9d0);
      }
      iVar8 = FUN_1401dba84(local_1568,L"HYPERLINK",&local_1658,0);
      if (iVar8 != 0) {
        FUN_1401db9a0(local_aa0,local_1658);
        FUN_1400211a0(&local_c40,L"Inactive");
        FUN_1401de0c0(local_aa0,&local_c40,param_1 + 0xc764);
        LOCK();
        piVar1 = (int *)(local_c40 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400211a0(&local_c38,L"Active");
        FUN_1401de0c0(local_aa0,&local_c38,param_1 + 0xc768);
        LOCK();
        piVar1 = (int *)(local_c38 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400211a0(&local_c30,L"StatusbarInactive");
        FUN_1401de0c0(local_aa0,&local_c30,param_1 + 0xc76c);
        LOCK();
        piVar1 = (int *)(local_c30 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400211a0(&local_c28,L"StatusbarActive");
        FUN_1401de0c0(local_aa0,&local_c28,param_1 + 0xc770);
        LOCK();
        piVar1 = (int *)(local_c28 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1401dba08(local_aa0);
      }
      LOCK();
      piVar1 = (int *)(local_1658 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1401dba08(local_1568);
    }
    uVar9 = *(undefined4 *)(param_1 + 0xc670);
    *(undefined4 *)(param_1 + 0xc6b0) = uVar9;
    *(undefined4 *)(param_1 + 0xc6a4) = uVar9;
    *(undefined4 *)(param_1 + 0xc6a8) = uVar9;
    *(undefined4 *)(param_1 + 0xc6ac) = uVar9;
    iVar8 = FUN_1401dba84(local_1608,L"OUTLOOK",&local_1668,0);
    if (iVar8 != 0) {
      FUN_1401db9a0(local_9c0,local_1668);
      lVar15 = FUN_140101490();
      if (lVar15 == 0) {
                    /* WARNING: Subroutine does not return */
        FUN_140005e10(0x80004005);
      }
      local_15f0 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar15);
      local_15f0 = local_15f0 + 0x18;
      iVar8 = FUN_1401dba84(local_9c0,L"CAPTION",&local_15f0,0);
      if (iVar8 != 0) {
        FUN_1401db9a0(local_598,local_15f0);
        FUN_1400211a0(&local_c20,L"TextNormal");
        FUN_1401de0c0(local_598,&local_c20,(undefined4 *)(param_1 + 0xc6b0));
        LOCK();
        piVar1 = (int *)(local_c20 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1401dba08(local_598);
      }
      iVar8 = FUN_1401dba84(local_9c0,L"PAGEBUTTON",&local_15f0,0);
      if (iVar8 != 0) {
        FUN_1401db9a0(local_a90,local_15f0);
        puVar14 = (undefined8 *)FUN_1401e3a5c(&local_7f0,L"IDB_OFFICE2007_OUTLOOK_BTN_PAGE");
        uVar16 = *puVar14;
        FUN_1400211a0(&local_c18,L"BACK");
        FUN_1401de168(local_a90,&local_c18,param_1 + 0x56f0,uVar16);
        LOCK();
        piVar1 = (int *)(local_c18 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_7f0 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400211a0(&local_c10,L"TextNormal");
        FUN_1401de0c0(local_a90,&local_c10,param_1 + 0xc6a4);
        LOCK();
        piVar1 = (int *)(local_c10 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400211a0(&local_c08,L"TextHighlighted");
        FUN_1401de0c0(local_a90,&local_c08,param_1 + 0xc6a8);
        LOCK();
        piVar1 = (int *)(local_c08 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1400211a0(&local_c00,L"TextPressed");
        FUN_1401de0c0(local_a90,&local_c00,param_1 + 0xc6ac);
        LOCK();
        piVar1 = (int *)(local_c00 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1401dba08(local_a90);
      }
      iVar8 = FUN_1401dba84(local_9c0,&DAT_1403150b8,&local_15f0,0);
      if (iVar8 != 0) {
        FUN_1401db9a0(local_588,local_15f0);
        puVar14 = (undefined8 *)FUN_1401e3a5c(&local_7e8,L"IDB_OFFICE2007_OUTLOOK_BAR_BACK");
        uVar16 = *puVar14;
        FUN_1400211a0(&local_bf8,L"BACK");
        FUN_1401de168(local_588,&local_bf8,param_1 + 0x54f0,uVar16);
        LOCK();
        piVar1 = (int *)(local_bf8 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        LOCK();
        piVar1 = (int *)(local_7e8 + -8);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 + -1 < 1) {
          (*(code *)PTR__guard_dispatch_icall_1402e8838)();
        }
        FUN_1401dba08(local_588);
      }
      LOCK();
      piVar1 = (int *)(local_15f0 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1401dba08(local_9c0);
    }
    *(undefined4 *)(param_1 + 0xc75c) = *(undefined4 *)(param_1 + 0x218);
    *(undefined4 *)(param_1 + 0xc760) = *(undefined4 *)(param_1 + 0x214);
    iVar8 = FUN_1401dba84(local_1608,L"POPUP",&local_1668,0);
    if (iVar8 != 0) {
      FUN_1401db9a0(local_5c8,local_1668);
      FUN_1400211a0(&local_bf0,L"GradientFillLight");
      FUN_1401de0c0(local_5c8,&local_bf0,(undefined4 *)(param_1 + 0xc75c));
      LOCK();
      piVar1 = (int *)(local_bf0 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1400211a0(&local_be8,L"GradientFillDark");
      FUN_1401de0c0(local_5c8,&local_be8,(undefined4 *)(param_1 + 0xc760));
      LOCK();
      piVar1 = (int *)(local_be8 + -8);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 + -1 < 1) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)();
      }
      FUN_1401dba08(local_5c8);
    }
  }
  if (lVar26 != 0) {
    lVar15 = FUN_1401297ac();
    *(longlong *)(lVar15 + 0x18) = lVar26;
  }
  LOCK();
  piVar1 = (int *)(local_1668 + -8);
  iVar8 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar8 + -1 < 1) {
    (*(code *)PTR__guard_dispatch_icall_1402e8838)();
  }
LAB_1401f5daa:
  FUN_1401dba08(local_1608);
  return;
}


=== HEADER @ FUN_14014384c 14014384c

void FUN_14014384c(longlong param_1)

{
  longlong lVar1;
  HTHEME pvVar2;
  HWND pHVar3;
  HWND hwnd;
  
  lVar1 = FUN_14010423c();
  hwnd = (HWND)0x0;
  if (lVar1 == 0) {
LAB_140143883:
    pHVar3 = (HWND)0x0;
  }
  else {
    lVar1 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar1);
    if (lVar1 == 0) goto LAB_140143883;
    pHVar3 = *(HWND *)(lVar1 + 0x40);
  }
  pvVar2 = OpenThemeData(pHVar3,L"WINDOW");
  *(HTHEME *)(param_1 + 8) = pvVar2;
  lVar1 = FUN_14010423c();
  if (lVar1 == 0) {
LAB_1401438c2:
    pHVar3 = (HWND)0x0;
  }
  else {
    lVar1 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar1);
    if (lVar1 == 0) goto LAB_1401438c2;
    pHVar3 = *(HWND *)(lVar1 + 0x40);
  }
  pvVar2 = OpenThemeData(pHVar3,L"TOOLBAR");
  *(HTHEME *)(param_1 + 0x10) = pvVar2;
  lVar1 = FUN_14010423c();
  if (lVar1 == 0) {
LAB_140143901:
    pHVar3 = (HWND)0x0;
  }
  else {
    lVar1 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar1);
    if (lVar1 == 0) goto LAB_140143901;
    pHVar3 = *(HWND *)(lVar1 + 0x40);
  }
  pvVar2 = OpenThemeData(pHVar3,L"BUTTON");
  *(HTHEME *)(param_1 + 0x20) = pvVar2;
  lVar1 = FUN_14010423c();
  if (lVar1 == 0) {
LAB_140143940:
    pHVar3 = (HWND)0x0;
  }
  else {
    lVar1 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar1);
    if (lVar1 == 0) goto LAB_140143940;
    pHVar3 = *(HWND *)(lVar1 + 0x40);
  }
  pvVar2 = OpenThemeData(pHVar3,L"STATUS");
  *(HTHEME *)(param_1 + 0x28) = pvVar2;
  lVar1 = FUN_14010423c();
  if (lVar1 == 0) {
LAB_14014397f:
    pHVar3 = (HWND)0x0;
  }
  else {
    lVar1 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar1);
    if (lVar1 == 0) goto LAB_14014397f;
    pHVar3 = *(HWND *)(lVar1 + 0x40);
  }
  pvVar2 = OpenThemeData(pHVar3,L"REBAR");
  *(HTHEME *)(param_1 + 0x18) = pvVar2;
  lVar1 = FUN_14010423c();
  if (lVar1 == 0) {
LAB_1401439be:
    pHVar3 = (HWND)0x0;
  }
  else {
    lVar1 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar1);
    if (lVar1 == 0) goto LAB_1401439be;
    pHVar3 = *(HWND *)(lVar1 + 0x40);
  }
  pvVar2 = OpenThemeData(pHVar3,L"COMBOBOX");
  *(HTHEME *)(param_1 + 0x30) = pvVar2;
  lVar1 = FUN_14010423c();
  if (lVar1 == 0) {
LAB_1401439fd:
    pHVar3 = (HWND)0x0;
  }
  else {
    lVar1 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar1);
    if (lVar1 == 0) goto LAB_1401439fd;
    pHVar3 = *(HWND *)(lVar1 + 0x40);
  }
  pvVar2 = OpenThemeData(pHVar3,L"PROGRESS");
  *(HTHEME *)(param_1 + 0x38) = pvVar2;
  lVar1 = FUN_14010423c();
  if (lVar1 == 0) {
LAB_140143a3c:
    pHVar3 = (HWND)0x0;
  }
  else {
    lVar1 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar1);
    if (lVar1 == 0) goto LAB_140143a3c;
    pHVar3 = *(HWND *)(lVar1 + 0x40);
  }
  pvVar2 = OpenThemeData(pHVar3,L"HEADER");
  *(HTHEME *)(param_1 + 0x40) = pvVar2;
  lVar1 = FUN_14010423c();
  if (lVar1 == 0) {
LAB_140143a7b:
    pHVar3 = (HWND)0x0;
  }
  else {
    lVar1 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar1);
    if (lVar1 == 0) goto LAB_140143a7b;
    pHVar3 = *(HWND *)(lVar1 + 0x40);
  }
  pvVar2 = OpenThemeData(pHVar3,L"SCROLLBAR");
  *(HTHEME *)(param_1 + 0x48) = pvVar2;
  lVar1 = FUN_14010423c();
  if (lVar1 == 0) {
LAB_140143aba:
    pHVar3 = (HWND)0x0;
  }
  else {
    lVar1 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar1);
    if (lVar1 == 0) goto LAB_140143aba;
    pHVar3 = *(HWND *)(lVar1 + 0x40);
  }
  pvVar2 = OpenThemeData(pHVar3,L"EXPLORERBAR");
  *(HTHEME *)(param_1 + 0x50) = pvVar2;
  lVar1 = FUN_14010423c();
  if (lVar1 == 0) {
LAB_140143af9:
    pHVar3 = (HWND)0x0;
  }
  else {
    lVar1 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar1);
    if (lVar1 == 0) goto LAB_140143af9;
    pHVar3 = *(HWND *)(lVar1 + 0x40);
  }
  pvVar2 = OpenThemeData(pHVar3,L"TREEVIEW");
  *(HTHEME *)(param_1 + 0x58) = pvVar2;
  lVar1 = FUN_14010423c();
  if (lVar1 == 0) {
LAB_140143b38:
    pHVar3 = (HWND)0x0;
  }
  else {
    lVar1 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar1);
    if (lVar1 == 0) goto LAB_140143b38;
    pHVar3 = *(HWND *)(lVar1 + 0x40);
  }
  pvVar2 = OpenThemeData(pHVar3,L"STARTPANEL");
  *(HTHEME *)(param_1 + 0x60) = pvVar2;
  lVar1 = FUN_14010423c();
  if (lVar1 == 0) {
LAB_140143b77:
    pHVar3 = (HWND)0x0;
  }
  else {
    lVar1 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar1);
    if (lVar1 == 0) goto LAB_140143b77;
    pHVar3 = *(HWND *)(lVar1 + 0x40);
  }
  pvVar2 = OpenThemeData(pHVar3,L"TASKBAND");
  *(HTHEME *)(param_1 + 0x68) = pvVar2;
  lVar1 = FUN_14010423c();
  if (lVar1 == 0) {
LAB_140143bb6:
    pHVar3 = (HWND)0x0;
  }
  else {
    lVar1 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar1);
    if (lVar1 == 0) goto LAB_140143bb6;
    pHVar3 = *(HWND *)(lVar1 + 0x40);
  }
  pvVar2 = OpenThemeData(pHVar3,L"TASKBAR");
  *(HTHEME *)(param_1 + 0x70) = pvVar2;
  lVar1 = FUN_14010423c();
  if (lVar1 == 0) {
LAB_140143bf5:
    pHVar3 = (HWND)0x0;
  }
  else {
    lVar1 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar1);
    if (lVar1 == 0) goto LAB_140143bf5;
    pHVar3 = *(HWND *)(lVar1 + 0x40);
  }
  pvVar2 = OpenThemeData(pHVar3,L"SPIN");
  *(HTHEME *)(param_1 + 0x78) = pvVar2;
  lVar1 = FUN_14010423c();
  if (lVar1 == 0) {
LAB_140143c34:
    pHVar3 = (HWND)0x0;
  }
  else {
    lVar1 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar1);
    if (lVar1 == 0) goto LAB_140143c34;
    pHVar3 = *(HWND *)(lVar1 + 0x40);
  }
  pvVar2 = OpenThemeData(pHVar3,L"TAB");
  *(HTHEME *)(param_1 + 0x80) = pvVar2;
  lVar1 = FUN_14010423c();
  if (lVar1 == 0) {
LAB_140143c76:
    pHVar3 = (HWND)0x0;
  }
  else {
    lVar1 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar1);
    if (lVar1 == 0) goto LAB_140143c76;
    pHVar3 = *(HWND *)(lVar1 + 0x40);
  }
  pvVar2 = OpenThemeData(pHVar3,L"TOOLTIP");
  *(HTHEME *)(param_1 + 0x88) = pvVar2;
  lVar1 = FUN_14010423c();
  if (lVar1 != 0) {
    lVar1 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar1);
    if (lVar1 != 0) {
      pHVar3 = *(HWND *)(lVar1 + 0x40);
      goto LAB_140143cbb;
    }
  }
  pHVar3 = (HWND)0x0;
LAB_140143cbb:
  pvVar2 = OpenThemeData(pHVar3,L"TRACKBAR");
  *(HTHEME *)(param_1 + 0x90) = pvVar2;
  lVar1 = FUN_14010423c();
  if (lVar1 != 0) {
    lVar1 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar1);
    if (lVar1 != 0) {
      hwnd = *(HWND *)(lVar1 + 0x40);
    }
  }
  pvVar2 = OpenThemeData(hwnd,L"MENU");
  *(HTHEME *)(param_1 + 0x98) = pvVar2;
  return;
}


=== @VER	9 @ FUN_14007a2f0 14007a2f0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14007a2f0(longlong param_1,char param_2)

{
  undefined8 *puVar1;
  int iVar2;
  double dVar3;
  double dVar4;
  undefined2 uVar5;
  short sVar6;
  undefined8 uVar7;
  longlong *plVar8;
  short *****pppppsVar9;
  longlong lVar10;
  short *psVar11;
  longlong *plVar12;
  int iVar13;
  undefined8 *puVar14;
  wchar_t *pwVar15;
  undefined8 *****pppppuVar16;
  int iVar17;
  wchar_t *pwVar18;
  longlong *plVar19;
  ulonglong uVar20;
  int iVar21;
  ulonglong uVar22;
  double dVar23;
  undefined1 auStack_1d8 [32];
  undefined8 *****local_1b8;
  undefined8 uStack_1b0;
  undefined8 local_1a8;
  ulonglong local_1a0;
  undefined1 local_190 [8];
  longlong *local_188;
  short *****local_180;
  undefined8 uStack_178;
  ulonglong local_170;
  ulonglong local_168;
  longlong local_158 [8];
  longlong alStack_118 [24];
  ulonglong local_58;
  
  local_58 = DAT_1403f19c0 ^ (ulonglong)auStack_1d8;
  if (param_2 != '\0') {
    uVar7 = FUN_1400589c0(*(longlong *)(param_1 + 0x18) + 0x10);
    uVar7 = FUN_1400589c0(uVar7);
    uVar7 = FUN_140058700(uVar7,L"\' Header Section");
    FUN_1400589c0(uVar7);
  }
  uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@VER\t9");
  FUN_1400589c0(uVar7);
  uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@EXVER");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  uVar7 = FUN_140056f10(uVar7,*(undefined4 *)(*(longlong *)(param_1 + 8) + 4));
  FUN_1400589c0(uVar7);
  uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@TITLE");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  lVar10 = *(longlong *)(param_1 + 8);
  puVar14 = (undefined8 *)(lVar10 + 0x10);
  if (7 < *(ulonglong *)(lVar10 + 0x28)) {
    puVar14 = (undefined8 *)*puVar14;
  }
  uVar7 = FUN_140059b10(uVar7,puVar14,*(undefined8 *)(lVar10 + 0x20));
  FUN_1400589c0(uVar7);
  uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@SORT");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  lVar10 = *(longlong *)(param_1 + 8);
  puVar14 = (undefined8 *)(lVar10 + 0x30);
  if (7 < *(ulonglong *)(lVar10 + 0x48)) {
    puVar14 = (undefined8 *)*puVar14;
  }
  uVar7 = FUN_140059b10(uVar7,puVar14,*(undefined8 *)(lVar10 + 0x40));
  FUN_1400589c0(uVar7);
  uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@ARTIST");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  lVar10 = *(longlong *)(param_1 + 8);
  puVar14 = (undefined8 *)(lVar10 + 0x50);
  if (7 < *(ulonglong *)(lVar10 + 0x68)) {
    puVar14 = (undefined8 *)*puVar14;
  }
  uVar7 = FUN_140059b10(uVar7,puVar14,*(undefined8 *)(lVar10 + 0x60));
  FUN_1400589c0(uVar7);
  if (*(longlong *)(*(longlong *)(param_1 + 8) + 0x80) != 0) {
    uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@GENRE");
    uVar7 = FUN_140058700(uVar7,&DAT_140351350);
    lVar10 = *(longlong *)(param_1 + 8);
    puVar14 = (undefined8 *)(lVar10 + 0x70);
    if (7 < *(ulonglong *)(lVar10 + 0x88)) {
      puVar14 = (undefined8 *)*puVar14;
    }
    uVar7 = FUN_140059b10(uVar7,puVar14,*(undefined8 *)(lVar10 + 0x80));
    FUN_1400589c0(uVar7);
  }
  uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@DESIGN");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  lVar10 = *(longlong *)(param_1 + 8);
  puVar14 = (undefined8 *)(lVar10 + 0x90);
  if (7 < *(ulonglong *)(lVar10 + 0xa8)) {
    puVar14 = (undefined8 *)*puVar14;
  }
  uVar7 = FUN_140059b10(uVar7,puVar14,*(undefined8 *)(lVar10 + 0xa0));
  FUN_1400589c0(uVar7);
  uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@DIFF");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  uVar7 = FUN_140056f10(uVar7,*(undefined4 *)(*(longlong *)(param_1 + 8) + 0xb0));
  FUN_1400589c0(uVar7);
  uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@LEVEL");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  lVar10 = *(longlong *)(param_1 + 8);
  puVar14 = (undefined8 *)(lVar10 + 0xb8);
  if (7 < *(ulonglong *)(lVar10 + 0xd0)) {
    puVar14 = (undefined8 *)*puVar14;
  }
  uVar7 = FUN_140059b10(uVar7,puVar14,*(undefined8 *)(lVar10 + 200));
  FUN_1400589c0(uVar7);
  if (*(int *)(*(longlong *)(param_1 + 8) + 0xb0) == 4) {
    uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@WEATTR");
    uVar7 = FUN_140058700(uVar7,&DAT_140351350);
    lVar10 = *(longlong *)(param_1 + 8);
    puVar14 = (undefined8 *)(lVar10 + 0xd8);
    if (7 < *(ulonglong *)(lVar10 + 0xf0)) {
      puVar14 = (undefined8 *)*puVar14;
    }
    uVar7 = FUN_140059b10(uVar7,puVar14,*(undefined8 *)(lVar10 + 0xe8));
    FUN_1400589c0(uVar7);
  }
  uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@CONST");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  uVar7 = FUN_140056cf0(uVar7,*(undefined8 *)(*(longlong *)(param_1 + 8) + 0xf8));
  FUN_1400589c0(uVar7);
  uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@SONGID");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  lVar10 = *(longlong *)(param_1 + 8);
  puVar14 = (undefined8 *)(lVar10 + 0x100);
  if (7 < *(ulonglong *)(lVar10 + 0x118)) {
    puVar14 = (undefined8 *)*puVar14;
  }
  uVar7 = FUN_140059b10(uVar7,puVar14,*(undefined8 *)(lVar10 + 0x110));
  FUN_1400589c0(uVar7);
  if (param_2 != '\0') {
    FUN_1400589c0(*(longlong *)(param_1 + 0x18) + 0x10);
  }
  uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@BGM");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  lVar10 = *(longlong *)(param_1 + 8);
  puVar14 = (undefined8 *)(lVar10 + 0x120);
  if (7 < *(ulonglong *)(lVar10 + 0x138)) {
    puVar14 = (undefined8 *)*puVar14;
  }
  uVar7 = FUN_140059b10(uVar7,puVar14,*(undefined8 *)(lVar10 + 0x130));
  FUN_1400589c0(uVar7);
  uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@BGMOFS");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  uVar7 = FUN_140056cf0(uVar7,*(undefined8 *)(*(longlong *)(param_1 + 8) + 0x140));
  FUN_1400589c0(uVar7);
  uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@BGMPRV");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  uVar7 = FUN_140056cf0(uVar7,*(undefined8 *)(*(longlong *)(param_1 + 8) + 0x148));
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  uVar7 = FUN_140056cf0(uVar7,*(undefined8 *)(*(longlong *)(param_1 + 8) + 0x150));
  FUN_1400589c0(uVar7);
  if (param_2 != '\0') {
    FUN_1400589c0(*(longlong *)(param_1 + 0x18) + 0x10);
  }
  uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@JACKET");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  lVar10 = *(longlong *)(param_1 + 8);
  puVar14 = (undefined8 *)(lVar10 + 0x158);
  if (7 < *(ulonglong *)(lVar10 + 0x170)) {
    puVar14 = (undefined8 *)*puVar14;
  }
  uVar7 = FUN_140059b10(uVar7,puVar14,*(undefined8 *)(lVar10 + 0x168));
  FUN_1400589c0(uVar7);
  lVar10 = *(longlong *)(param_1 + 0x18) + 0x10;
  if (*(longlong *)(*(longlong *)(param_1 + 8) + 0x1a8) == 0) {
    uVar7 = FUN_140058700(lVar10,L"@BGIMG");
    uVar7 = FUN_140058700(uVar7,&DAT_140351350);
    puVar14 = (undefined8 *)(*(longlong *)(param_1 + 8) + 0x178);
  }
  else {
    uVar7 = FUN_140058700(lVar10,L"@BGSCENE");
    uVar7 = FUN_140058700(uVar7,&DAT_140351350);
    puVar14 = (undefined8 *)(*(longlong *)(param_1 + 8) + 0x198);
  }
  puVar1 = puVar14 + 2;
  if (7 < (ulonglong)puVar14[3]) {
    puVar14 = (undefined8 *)*puVar14;
  }
  uVar7 = FUN_140059b10(uVar7,puVar14,*puVar1);
  FUN_1400589c0(uVar7);
  uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@BGMODE");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  uVar7 = FUN_140058700(uVar7,L"PASSIVE");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  pwVar18 = L"FALSE";
  pwVar15 = L"FALSE";
  if (*(char *)(*(longlong *)(param_1 + 8) + 0x1b8) == '\0') {
    pwVar15 = L"TRUE";
  }
  uVar7 = FUN_140058700(uVar7,pwVar15);
  FUN_1400589c0(uVar7);
  uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@FLDCOL");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  uVar7 = FUN_140056f10(uVar7,*(undefined4 *)(*(longlong *)(param_1 + 8) + 0x1e0));
  FUN_1400589c0(uVar7);
  lVar10 = *(longlong *)(param_1 + 0x18) + 0x10;
  if (*(longlong *)(*(longlong *)(param_1 + 8) + 0x218) == 0) {
    uVar7 = FUN_140058700(lVar10,L"@FLDIMG");
    uVar7 = FUN_140058700(uVar7,&DAT_140351350);
    puVar14 = (undefined8 *)(*(longlong *)(param_1 + 8) + 0x1e8);
  }
  else {
    uVar7 = FUN_140058700(lVar10,L"@FLDSCENE");
    uVar7 = FUN_140058700(uVar7,&DAT_140351350);
    puVar14 = (undefined8 *)(*(longlong *)(param_1 + 8) + 0x208);
  }
  puVar1 = puVar14 + 2;
  if (7 < (ulonglong)puVar14[3]) {
    puVar14 = (undefined8 *)*puVar14;
  }
  uVar7 = FUN_140059b10(uVar7,puVar14,*puVar1);
  FUN_1400589c0(uVar7);
  if (param_2 != '\0') {
    FUN_1400589c0(*(longlong *)(param_1 + 0x18) + 0x10);
  }
  uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@FLAG");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  uVar7 = FUN_140058700(uVar7,&DAT_14038aac8);
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  pwVar15 = L"FALSE";
  if (*(char *)(*(longlong *)(param_1 + 8) + 0x238) != '\0') {
    pwVar15 = L"TRUE";
  }
  uVar7 = FUN_140058700(uVar7,pwVar15);
  FUN_1400589c0(uVar7);
  uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@FLAG");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  uVar7 = FUN_140058700(uVar7,L"SOFFSET");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  pwVar15 = L"FALSE";
  if (*(char *)(*(longlong *)(param_1 + 8) + 0x239) != '\0') {
    pwVar15 = L"TRUE";
  }
  uVar7 = FUN_140058700(uVar7,pwVar15);
  FUN_1400589c0(uVar7);
  uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@FLAG");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  uVar7 = FUN_140058700(uVar7,L"CLICK");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  pwVar15 = L"FALSE";
  if (*(char *)(*(longlong *)(param_1 + 8) + 0x23a) != '\0') {
    pwVar15 = L"TRUE";
  }
  uVar7 = FUN_140058700(uVar7,pwVar15);
  FUN_1400589c0(uVar7);
  uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@FLAG");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  uVar7 = FUN_140058700(uVar7,L"EXLONG");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  pwVar15 = L"FALSE";
  if (*(char *)(*(longlong *)(param_1 + 8) + 0x23b) != '\0') {
    pwVar15 = L"TRUE";
  }
  uVar7 = FUN_140058700(uVar7,pwVar15);
  FUN_1400589c0(uVar7);
  uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@FLAG");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  uVar7 = FUN_140058700(uVar7,&DAT_14038aaf8);
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  pwVar15 = L"FALSE";
  if (*(char *)(*(longlong *)(param_1 + 8) + 0x23c) != '\0') {
    pwVar15 = L"TRUE";
  }
  uVar7 = FUN_140058700(uVar7,pwVar15);
  FUN_1400589c0(uVar7);
  uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@FLAG");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  uVar7 = FUN_140058700(uVar7,L"HIPRECISION");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  uVar7 = FUN_140058700(uVar7,L"TRUE");
  FUN_1400589c0(uVar7);
  uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@FLAG");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  uVar7 = FUN_140058700(uVar7,L"EXFIELD");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  if (*(char *)(*(longlong *)(param_1 + 8) + 0xc) != '\0') {
    pwVar18 = L"TRUE";
  }
  uVar7 = FUN_140058700(uVar7,pwVar18);
  FUN_1400589c0(uVar7);
  if (param_2 != '\0') {
    FUN_1400589c0(*(longlong *)(param_1 + 0x18) + 0x10);
  }
  uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@ATINFO");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  uVar7 = FUN_140058700(uVar7,L"AUTHORS");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  lVar10 = *(longlong *)(param_1 + 8);
  puVar14 = (undefined8 *)(lVar10 + 0x240);
  if (7 < *(ulonglong *)(lVar10 + 600)) {
    puVar14 = (undefined8 *)*puVar14;
  }
  uVar7 = FUN_140059b10(uVar7,puVar14,*(undefined8 *)(lVar10 + 0x250));
  FUN_1400589c0(uVar7);
  uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@ATINFO");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  uVar7 = FUN_140058700(uVar7,L"SITES");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  lVar10 = *(longlong *)(param_1 + 8);
  puVar14 = (undefined8 *)(lVar10 + 0x260);
  if (7 < *(ulonglong *)(lVar10 + 0x278)) {
    puVar14 = (undefined8 *)*puVar14;
  }
  uVar7 = FUN_140059b10(uVar7,puVar14,*(undefined8 *)(lVar10 + 0x270));
  FUN_1400589c0(uVar7);
  uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@DLURL");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  lVar10 = *(longlong *)(param_1 + 8);
  puVar14 = (undefined8 *)(lVar10 + 0x280);
  if (7 < *(ulonglong *)(lVar10 + 0x298)) {
    puVar14 = (undefined8 *)*puVar14;
  }
  uVar7 = FUN_140059b10(uVar7,puVar14,*(undefined8 *)(lVar10 + 0x290));
  FUN_1400589c0(uVar7);
  uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@COPYRIGHT");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  lVar10 = *(longlong *)(param_1 + 8);
  puVar14 = (undefined8 *)(lVar10 + 0x2a0);
  if (7 < *(ulonglong *)(lVar10 + 0x2b8)) {
    puVar14 = (undefined8 *)*puVar14;
  }
  uVar7 = FUN_140059b10(uVar7,puVar14,*(undefined8 *)(lVar10 + 0x2b0));
  FUN_1400589c0(uVar7);
  uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@LICENSE");
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  lVar10 = *(longlong *)(param_1 + 8);
  puVar14 = (undefined8 *)(lVar10 + 0x2c0);
  if (7 < *(ulonglong *)(lVar10 + 0x2d8)) {
    puVar14 = (undefined8 *)*puVar14;
  }
  uVar7 = FUN_140059b10(uVar7,puVar14,*(undefined8 *)(lVar10 + 0x2d0));
  uVar7 = FUN_140058700(uVar7,&DAT_140351350);
  lVar10 = *(longlong *)(param_1 + 8);
  puVar14 = (undefined8 *)(lVar10 + 0x2e0);
  if (7 < *(ulonglong *)(lVar10 + 0x2f8)) {
    puVar14 = (undefined8 *)*puVar14;
  }
  uVar7 = FUN_140059b10(uVar7,puVar14,*(undefined8 *)(lVar10 + 0x2f0));
  FUN_1400589c0(uVar7);
  FUN_1402d2e00(local_158,0,0xf8);
  FUN_140056be0(local_158,*(longlong *)(param_1 + 8) + 0x300);
  uStack_178 = 0;
  local_170 = 0;
  local_168 = 7;
  local_180 = (short *****)0x0;
  do {
    local_188 = *(longlong **)
                 (*(longlong *)((longlong)alStack_118 + (longlong)*(int *)(local_158[0] + 4)) + 8);
    (**(code **)(*local_188 + 8))();
    plVar8 = (longlong *)FUN_1400469d0(local_190);
    uVar5 = (**(code **)(*plVar8 + 0x60))(plVar8,10);
    if ((local_188 != (longlong *)0x0) &&
       (puVar14 = (undefined8 *)(**(code **)(*local_188 + 0x10))(), puVar14 != (undefined8 *)0x0)) {
      (**(code **)*puVar14)(puVar14,1);
    }
    plVar8 = (longlong *)FUN_140059dd0(local_158,&local_180,uVar5);
    if ((*(byte *)((longlong)*(int *)(*plVar8 + 4) + 0x10 + (longlong)plVar8) & 6) != 0) {
      FUN_140002a40(&local_180);
      FUN_140043bf0(local_158);
      uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@TICKS");
      uVar7 = FUN_140058700(uVar7,&DAT_140351350);
      uVar7 = FUN_140056f10(uVar7,0x1e0);
      FUN_1400589c0(uVar7);
      if (param_2 != '\0') {
        FUN_1400589c0(*(longlong *)(param_1 + 0x18) + 0x10);
      }
      plVar8 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x378);
      for (plVar19 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x370); plVar19 != plVar8;
          plVar19 = plVar19 + 2) {
        if (-1 < *(int *)(*plVar19 + 0x20)) {
          uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@BEAT");
          uVar7 = FUN_140058700(uVar7,&DAT_140351350);
          uVar7 = FUN_140056f10(uVar7,*(undefined4 *)(*plVar19 + 0x20));
          uVar7 = FUN_140058700(uVar7,&DAT_140351350);
          uVar7 = FUN_140056f10(uVar7,*(undefined4 *)(*plVar19 + 0x24));
          uVar7 = FUN_140058700(uVar7,&DAT_140351350);
          uVar7 = FUN_140056f10(uVar7,*(undefined4 *)(*plVar19 + 0x28));
          FUN_1400589c0(uVar7);
        }
      }
      if (param_2 != '\0') {
        FUN_1400589c0(*(longlong *)(param_1 + 0x18) + 0x10);
      }
      dVar4 = DAT_140398750;
      dVar3 = DAT_140398678;
      plVar8 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x360);
      for (plVar19 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x358); plVar19 != plVar8;
          plVar19 = plVar19 + 2) {
        iVar2 = *(int *)(*plVar19 + 0x20);
        iVar17 = 0;
        iVar13 = 0;
        if (iVar2 != 0) {
          iVar13 = 0;
          dVar23 = dVar3;
          for (plVar12 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x370);
              plVar12 != *(longlong **)(*(longlong *)(param_1 + 8) + 0x378); plVar12 = plVar12 + 2)
          {
            lVar10 = *plVar12;
            iVar21 = (int)((double)((*(int *)(lVar10 + 0x20) - iVar17) * 0x780) * dVar23) + iVar13;
            if (iVar2 <= iVar21) break;
            dVar23 = (double)*(int *)(lVar10 + 0x24) / (double)*(int *)(lVar10 + 0x28);
            iVar13 = iVar21;
            iVar17 = *(int *)(lVar10 + 0x20);
          }
          iVar17 = iVar17 + (int)(((double)(iVar2 - iVar13) / dVar4) / dVar23);
          iVar13 = (iVar2 - iVar13) % (int)(dVar23 * dVar4);
        }
        uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@BPM");
        uVar7 = FUN_140058700(uVar7,&DAT_140351350);
        uVar7 = FUN_140056f10(uVar7,iVar17);
        uVar7 = FUN_140058700(uVar7,&DAT_14038abcc);
        uVar7 = FUN_140056f10(uVar7,iVar13);
        uVar7 = FUN_140058700(uVar7,&DAT_140351350);
        uVar7 = FUN_140056cf0(uVar7,*(undefined8 *)(*plVar19 + 0x28));
        FUN_1400589c0(uVar7);
      }
      if (param_2 != '\0') {
        FUN_1400589c0(*(longlong *)(param_1 + 0x18) + 0x10);
      }
      plVar8 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x348);
      for (plVar19 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x340); plVar19 != plVar8;
          plVar19 = plVar19 + 2) {
        iVar2 = *(int *)(*plVar19 + 0x20);
        iVar17 = 0;
        iVar13 = 0;
        if (iVar2 != 0) {
          iVar13 = 0;
          dVar23 = dVar3;
          for (plVar12 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x370);
              plVar12 != *(longlong **)(*(longlong *)(param_1 + 8) + 0x378); plVar12 = plVar12 + 2)
          {
            lVar10 = *plVar12;
            iVar21 = (int)((double)((*(int *)(lVar10 + 0x20) - iVar17) * 0x780) * dVar23) + iVar13;
            if (iVar2 <= iVar21) break;
            dVar23 = (double)*(int *)(lVar10 + 0x24) / (double)*(int *)(lVar10 + 0x28);
            iVar13 = iVar21;
            iVar17 = *(int *)(lVar10 + 0x20);
          }
          iVar17 = iVar17 + (int)(((double)(iVar2 - iVar13) / dVar4) / dVar23);
          iVar13 = (iVar2 - iVar13) % (int)(dVar23 * dVar4);
        }
        uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@TIL");
        uVar7 = FUN_140058700(uVar7,&DAT_140351350);
        uVar7 = FUN_140056f10(uVar7,*(undefined4 *)(*plVar19 + 0x24));
        uVar7 = FUN_140058700(uVar7,&DAT_140351350);
        uVar7 = FUN_140056f10(uVar7,iVar17);
        uVar7 = FUN_140058700(uVar7,&DAT_14038abcc);
        uVar7 = FUN_140056f10(uVar7,iVar13);
        uVar7 = FUN_140058700(uVar7,&DAT_140351350);
        uVar7 = FUN_140056cf0(uVar7,*(undefined8 *)(*plVar19 + 0x28));
        FUN_1400589c0(uVar7);
      }
      if (param_2 != '\0') {
        FUN_1400589c0(*(longlong *)(param_1 + 0x18) + 0x10);
      }
      plVar8 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x390);
      plVar19 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x388);
      do {
        if (plVar19 == plVar8) {
          uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@MAINTIL");
          uVar7 = FUN_140058700(uVar7,&DAT_140351350);
          uVar7 = FUN_140056f10(uVar7,*(undefined4 *)(*(longlong *)(param_1 + 8) + 0x228));
          FUN_1400589c0(uVar7);
          if (0.0 < *(double *)(*(longlong *)(param_1 + 8) + 0x230)) {
            uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@MAINBPM");
            uVar7 = FUN_140058700(uVar7,&DAT_140351350);
            uVar7 = FUN_140056cf0(uVar7,*(undefined8 *)(*(longlong *)(param_1 + 8) + 0x230));
            FUN_1400589c0(uVar7);
          }
          uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@ENDHEAD");
          uVar7 = FUN_1400589c0(uVar7);
          FUN_1400589c0(uVar7);
          return;
        }
        iVar2 = *(int *)(*plVar19 + 0x20);
        iVar17 = 0;
        iVar13 = 0;
        if (iVar2 != 0) {
          iVar13 = 0;
          dVar23 = dVar3;
          for (plVar12 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x370);
              plVar12 != *(longlong **)(*(longlong *)(param_1 + 8) + 0x378); plVar12 = plVar12 + 2)
          {
            lVar10 = *plVar12;
            iVar21 = (int)((double)((*(int *)(lVar10 + 0x20) - iVar17) * 0x780) * dVar23) + iVar13;
            if (iVar2 <= iVar21) break;
            dVar23 = (double)*(int *)(lVar10 + 0x24) / (double)*(int *)(lVar10 + 0x28);
            iVar13 = iVar21;
            iVar17 = *(int *)(lVar10 + 0x20);
          }
          iVar17 = iVar17 + (int)(((double)(iVar2 - iVar13) / dVar4) / dVar23);
          iVar13 = (iVar2 - iVar13) % (int)(dVar23 * dVar4);
        }
        uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@SPDMOD");
        uVar7 = FUN_140058700(uVar7,&DAT_140351350);
        uVar7 = FUN_140056f10(uVar7,iVar17);
        uVar7 = FUN_140058700(uVar7,&DAT_14038abcc);
        uVar7 = FUN_140056f10(uVar7,iVar13);
        uVar7 = FUN_140058700(uVar7,&DAT_140351350);
        uVar7 = FUN_140056cf0(uVar7,*(undefined8 *)(*plVar19 + 0x28));
        FUN_1400589c0(uVar7);
        plVar19 = plVar19 + 2;
      } while( true );
    }
    uVar7 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@CMT");
    uVar7 = FUN_140058700(uVar7,&DAT_140351350);
    psVar11 = (short *)&DAT_1403484c8;
    if (local_170 == 0) {
      FUN_1400034a0(&local_1b8,&local_180);
    }
    else {
      pppppsVar9 = (short *****)&local_180;
      if (7 < local_168) {
        pppppsVar9 = local_180;
      }
      sVar6 = 0xd;
      do {
        if (*(short *)pppppsVar9 == sVar6) {
          uVar22 = 1;
          goto LAB_14007afbd;
        }
        psVar11 = psVar11 + 1;
        sVar6 = *psVar11;
      } while (sVar6 != 0);
      uVar22 = 0;
LAB_14007afbd:
      pppppsVar9 = (short *****)&local_180;
      if (7 < local_168) {
        pppppsVar9 = local_180;
      }
      psVar11 = (short *)&DAT_1403484c8;
      sVar6 = 0xd;
      do {
        if (*(short *)((longlong)pppppsVar9 + (local_170 - 1) * 2) == sVar6) {
          lVar10 = 1;
          goto LAB_14007affc;
        }
        psVar11 = psVar11 + 1;
        sVar6 = *psVar11;
      } while (sVar6 != 0);
      lVar10 = 0;
LAB_14007affc:
      uVar20 = (local_170 - uVar22) - lVar10;
      local_1b8 = (undefined8 *****)0x0;
      uStack_1b0 = 0;
      local_1a8 = 0;
      local_1a0 = 0;
      if (local_170 < uVar22) {
                    /* WARNING: Subroutine does not return */
        FUN_140008620();
      }
      if (local_170 - uVar22 < uVar20) {
        uVar20 = local_170 - uVar22;
      }
      pppppsVar9 = (short *****)&local_180;
      if (7 < local_168) {
        pppppsVar9 = local_180;
      }
      FUN_140003b50(&local_1b8,(short *)((longlong)pppppsVar9 + uVar22 * 2),uVar20);
    }
    pppppuVar16 = &local_1b8;
    if (7 < local_1a0) {
      pppppuVar16 = local_1b8;
    }
    uVar7 = FUN_140059b10(uVar7,pppppuVar16,local_1a8);
    FUN_1400589c0(uVar7);
    FUN_140002a40(&local_1b8);
  } while( true );
}


=== ^([0-9']+)([:>])([\S]*)$ @ FUN_140087180 140087180

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Type propagation algorithm not settling */

longlong FUN_140087180(longlong param_1,longlong *param_2)

{
  longlong *plVar1;
  longlong ******pppppplVar2;
  longlong ******pppppplVar3;
  int *piVar4;
  ushort uVar5;
  longlong *plVar6;
  char cVar7;
  undefined4 uVar8;
  undefined4 uVar9;
  int iVar10;
  int iVar11;
  longlong lVar12;
  undefined8 *puVar13;
  ushort *puVar14;
  char *pcVar15;
  longlong lVar16;
  longlong *****ppppplVar17;
  longlong ******pppppplVar18;
  undefined8 *******pppppppuVar19;
  longlong *******ppppppplVar20;
  short *psVar21;
  longlong ******pppppplVar22;
  char cVar23;
  char cVar24;
  ulonglong uVar25;
  bool bVar26;
  undefined1 auStack_398 [32];
  undefined1 *local_378;
  char local_368;
  undefined8 *******local_360;
  undefined8 uStack_358;
  undefined8 local_350;
  ulonglong local_348;
  char local_340;
  int local_33c;
  longlong *******local_338;
  longlong *plStack_330;
  ulonglong local_328;
  ulonglong uStack_320;
  undefined8 *******local_318;
  longlong *plStack_310;
  ulonglong local_308;
  ulonglong uStack_300;
  longlong ******local_2f8;
  longlong ******pppppplStack_2f0;
  undefined8 *******local_2e8;
  undefined8 uStack_2e0;
  longlong local_2d8;
  ulonglong local_2d0;
  undefined8 *******local_2c8;
  undefined8 uStack_2c0;
  longlong local_2b8;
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
  
  local_58 = DAT_1403f19c0 ^ (ulonglong)auStack_398;
  if (param_2[1] - *param_2 >> 5 == 0) {
    return (ulonglong)(uint7)(param_2[1] - *param_2 >> 0xd) << 8;
  }
  local_368 = '\0';
  cVar23 = '\0';
  local_340 = '\0';
  plStack_310 = (longlong *)0x0;
  local_308 = 0;
  uStack_300 = 7;
  local_318 = (undefined8 *******)0x0;
  uVar25 = 0;
  local_2f8 = (longlong ******)0x0;
  pppppplStack_2f0 = (longlong ******)0x0;
  FUN_14008d090(&local_2f8);
  FUN_14006e320(local_128,L"^([0-9\']+)([:>])([\\S]*)$");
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
  puVar13 = (undefined8 *)*param_2;
  if (7 < (ulonglong)puVar13[3]) {
    puVar13 = (undefined8 *)*puVar13;
  }
  lVar12 = -1;
  do {
    lVar12 = lVar12 + 1;
  } while (*(short *)((longlong)puVar13 + lVar12 * 2) != 0);
  local_378 = local_2a8;
  cVar7 = FUN_140075190(local_128,0,(longlong)puVar13 + lVar12 * 2,puVar13);
  pppppplVar22 = local_2f8;
  uVar8 = 1;
  if (cVar7 != '\0') {
    if ((lStack_1a0 - local_1a8) - 0x60U < 0x18) {
      lVar12 = FUN_14006e230(local_1a8 + 0x48,&local_360);
      lVar12 = *(longlong *)(lVar12 + 0x10);
      FUN_140002a40(&local_360);
      if (lVar12 != 0) {
        puVar13 = (undefined8 *)FUN_14006e230(local_1a8 + 0x30,&local_360);
        plVar6 = puVar13 + 2;
        if (7 < (ulonglong)puVar13[3]) {
          puVar13 = (undefined8 *)*puVar13;
        }
        if (*plVar6 == 1) {
          puVar14 = &DAT_14038a88c;
          lVar12 = 1;
          do {
            uVar5 = *(ushort *)((longlong)puVar14 + (longlong)puVar13 + -0x14038a88c);
            if (uVar5 != *puVar14) {
              iVar10 = 1;
              if (uVar5 < *puVar14) {
                iVar10 = -1;
              }
              goto LAB_1400873fe;
            }
            puVar14 = puVar14 + 1;
            lVar12 = lVar12 + -1;
          } while (lVar12 != 0);
          iVar10 = 0;
LAB_1400873fe:
          bVar26 = iVar10 == 0;
        }
        else {
          bVar26 = false;
        }
        local_368 = bVar26;
        FUN_140002a40(&local_360);
        pcVar15 = (char *)FUN_14006e230(local_1a8 + 0x48,&local_360);
        if (7 < *(ulonglong *)(pcVar15 + 0x18)) {
          pcVar15 = *(char **)pcVar15;
        }
        cVar23 = *pcVar15;
        FUN_140002a40(&local_360);
        puVar13 = (undefined8 *)FUN_14006e230(local_1a8 + 0x48,&local_360);
        local_338 = (undefined8 *******)0x0;
        plStack_330 = (longlong *)0x0;
        local_328 = 0;
        uStack_320 = 0;
        if (puVar13[2] == 0) {
                    /* WARNING: Subroutine does not return */
          FUN_140008620();
        }
        lVar16 = puVar13[2] + -1;
        lVar12 = -1;
        if (lVar16 != -1) {
          lVar12 = lVar16;
        }
        if (7 < (ulonglong)puVar13[3]) {
          puVar13 = (undefined8 *)*puVar13;
        }
        FUN_140003b50(&local_338,(longlong)puVar13 + 2,lVar12);
        uVar25 = local_328;
        local_318 = local_338;
        plStack_310 = plStack_330;
        local_308 = local_328;
        uStack_300 = uStack_320;
        local_328 = 0;
        uStack_320 = 7;
        local_338 = (longlong *******)((ulonglong)local_338 & 0xffffffffffff0000);
        FUN_140002a40(&local_338);
        FUN_140002a40(&local_360);
        puVar13 = (undefined8 *)FUN_14006e230(local_1a8 + 0x18);
        if (bVar26 == false) {
          ppppplVar17 = (longlong *****)FUN_14008cd20(puVar13);
          pppppplVar22[0x11] = ppppplVar17;
          FUN_140002a40(&local_360);
        }
        else {
          if (7 < (ulonglong)puVar13[3]) {
            puVar13 = (undefined8 *)*puVar13;
          }
          local_33c = FUN_1402a8c84(puVar13);
          FUN_140002a40(&local_360);
        }
        goto LAB_1400875f9;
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
    FUN_14006e560(local_128);
    lVar12 = 0;
    goto LAB_1400894ab;
  }
  bVar26 = false;
LAB_1400875f9:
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
  FUN_14006e560();
  if ((bVar26 == false) || (cVar7 = *(char *)(param_1 + 200), cVar7 == '\0')) {
    if (*(char *)(param_1 + 200) != '\0') {
      local_338 = (longlong *******)0x0;
      plStack_330 = (longlong *)0x0;
      FUN_14008d250(&local_338);
      *(undefined4 *)((longlong)local_338 + 0x24) =
           *(undefined4 *)(*(longlong *)(param_1 + 0xb0) + 0x24);
      *(undefined4 *)(local_338 + 5) = 7;
      *(undefined4 *)(local_338 + 0x13) = *(undefined4 *)(*(longlong *)(param_1 + 0xb0) + 0x98);
      local_338[0x11] = *(longlong *******)(param_1 + 0xc0);
      *(int *)((longlong)local_338 + 0x8c) = *(int *)((longlong)local_338 + 0x8c) + 1;
      puVar13 = *(undefined8 **)(param_1 + 0x40);
      if (puVar13 == *(undefined8 **)(param_1 + 0x48)) {
        FUN_1400209b0(param_1 + 0x38,puVar13,&local_338);
      }
      else {
        *puVar13 = 0;
        puVar13[1] = 0;
        if (plStack_330 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_330 + 1) = (int)plStack_330[1] + 1;
          UNLOCK();
        }
        *puVar13 = local_338;
        puVar13[1] = plStack_330;
        *(longlong *)(param_1 + 0x40) = *(longlong *)(param_1 + 0x40) + 0x10;
      }
      plVar6 = plStack_330;
      if (plStack_330 != (longlong *)0x0) {
        LOCK();
        plVar1 = plStack_330 + 1;
        lVar12 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar12 == 1) {
          (**(code **)*plStack_330)();
          LOCK();
          piVar4 = (int *)((longlong)plVar6 + 0xc);
          iVar10 = *piVar4;
          *piVar4 = *piVar4 + -1;
          UNLOCK();
          if (iVar10 == 1) {
            (**(code **)(*plVar6 + 8))();
          }
        }
      }
    }
    *(undefined1 *)(param_1 + 200) = 0;
    cVar7 = '\0';
    cVar24 = cVar23;
    cVar23 = '\0';
  }
  else {
    local_340 = cVar23;
    switch(*(undefined4 *)(*(longlong *)(param_1 + 0xb0) + 0x24)) {
    case 5:
      cVar24 = 'h';
      break;
    case 6:
      cVar24 = 's';
      break;
    default:
      cVar24 = '\0';
      break;
    case 8:
      cVar24 = 'H';
      break;
    case 9:
      cVar24 = 'S';
      break;
    case 10:
      cVar24 = 'C';
      break;
    case 0xc:
      cVar24 = 'T';
    }
  }
  switch(cVar24) {
  case 'C':
    goto switchD_14008782e_caseD_43;
  default:
    goto switchD_14008782e_caseD_44;
  case 'H':
  case 'S':
    if (local_368 != '\0') {
      if (cVar7 != '\0') {
        iVar10 = *(int *)(*(longlong *)(param_1 + 0xb0) + 0x24);
        if (iVar10 == 8) {
          *(undefined4 *)((longlong)pppppplVar22 + 0x24) = 8;
          *(undefined4 *)(pppppplVar22 + 7) = *(undefined4 *)(*(longlong *)(param_1 + 0xb0) + 0x38);
          *(undefined4 *)((longlong)pppppplVar22 + 0x3c) =
               *(undefined4 *)(*(longlong *)(param_1 + 0xb0) + 0x3c);
          *(uint *)(pppppplVar22 + 5) = (cVar23 == 'c') + 2;
        }
        else if (iVar10 == 9) {
          if (2 < uVar25) {
            *(undefined4 *)((longlong)pppppplVar22 + 0x24) = 9;
            local_360 = (undefined8 *******)0x0;
            uStack_358 = 0;
            local_350 = 0;
            local_348 = 0;
            pppppppuVar19 = &local_318;
            if (7 < uStack_300) {
              pppppppuVar19 = local_318;
            }
            FUN_140003b50(&local_360,pppppppuVar19,uVar25 != 0);
            pppppppuVar19 = &local_360;
            if (7 < local_348) {
              pppppppuVar19 = local_360;
            }
            uVar8 = FUN_14006e9d0(pppppppuVar19);
            *(undefined4 *)(pppppplVar22 + 7) = uVar8;
            FUN_140002a40(&local_360);
            local_360 = (undefined8 *******)0x0;
            uStack_358 = 0;
            local_350 = 0;
            local_348 = 0;
            if (local_308 == 0) goto LAB_140089522;
            pppppppuVar19 = &local_318;
            if (7 < uStack_300) {
              pppppppuVar19 = local_318;
            }
            FUN_140003b50(&local_360,(longlong)pppppppuVar19 + 2,local_308 != 1);
            pppppppuVar19 = &local_360;
            if (7 < local_348) {
              pppppppuVar19 = local_360;
            }
            uVar8 = FUN_14006e9d0(pppppppuVar19);
            *(undefined4 *)((longlong)pppppplVar22 + 0x3c) = uVar8;
            FUN_140002a40(&local_360);
            if (*(char *)(param_1 + 0xa4) == '\0') {
              local_360 = (undefined8 *******)0x0;
              uStack_358 = 0;
              local_350 = 0;
              local_348 = 0;
              if (local_308 < 2) goto LAB_140089522;
              pppppppuVar19 = &local_318;
              if (7 < uStack_300) {
                pppppppuVar19 = local_318;
              }
              FUN_140003b50(&local_360,(longlong)pppppppuVar19 + 4,local_308 != 2);
              pppppppuVar19 = &local_360;
              if (7 < local_348) {
                pppppppuVar19 = local_360;
              }
              uVar8 = FUN_14006e9d0(pppppppuVar19);
              *(undefined4 *)(pppppplVar22 + 8) = uVar8;
            }
            else {
              local_338 = (longlong *******)0x0;
              plStack_330 = (longlong *)0x0;
              local_328 = 0;
              uStack_320 = 0;
              if (local_308 < 2) goto LAB_140089522;
              pppppppuVar19 = &local_318;
              if (7 < uStack_300) {
                pppppppuVar19 = local_318;
              }
              FUN_140003b50(&local_338,(longlong)pppppppuVar19 + 4,local_308 != 2);
              local_360 = (undefined8 *******)0x0;
              uStack_358 = 0;
              local_350 = 0;
              local_348 = 0;
              if (local_308 < 3) {
                    /* WARNING: Subroutine does not return */
                FUN_140008620();
              }
              pppppppuVar19 = &local_318;
              if (7 < uStack_300) {
                pppppppuVar19 = local_318;
              }
              FUN_140003b50(&local_360,(longlong)pppppppuVar19 + 6,local_308 != 3);
              ppppppplVar20 = (longlong *******)&local_338;
              if (7 < uStack_320) {
                ppppppplVar20 = local_338;
              }
              iVar10 = FUN_14006e9d0(ppppppplVar20);
              pppppppuVar19 = &local_360;
              if (7 < local_348) {
                pppppppuVar19 = local_360;
              }
              iVar11 = FUN_14006e9d0(pppppppuVar19);
              *(int *)(pppppplVar22 + 8) = iVar11 + iVar10 * 0x24;
              FUN_140002a40(&local_360);
            }
            FUN_140002a40();
            *(uint *)(pppppplVar22 + 5) = (cVar23 == 'c') + 2;
            bVar26 = false;
            goto LAB_140087845;
          }
          break;
        }
      }
      goto LAB_140087842;
    }
    if (*(uint *)(param_1 + 0xa0) < 5) {
      if (2 < uVar25) {
LAB_140088416:
        pppppplVar3 = pppppplStack_2f0;
        pppppplVar18 = (longlong ******)FUN_1400f3188(200);
        local_338 = (longlong *******)pppppplVar18;
        if (pppppplVar18 == (longlong ******)0x0) {
          pppppplVar18 = (longlong ******)0x0;
        }
        else {
          *pppppplVar18 = (longlong *****)0x0;
          pppppplVar18[1] = (longlong *****)0x0;
          *(undefined4 *)(pppppplVar18 + 1) = 1;
          *(undefined4 *)((longlong)pppppplVar18 + 0xc) = 1;
          *pppppplVar18 =
               (longlong *****)std::_Ref_count_obj2<ChuniChartUgcParser::UgcRawNote>::vftable;
          FUN_14008d440(pppppplVar18 + 2,pppppplVar22);
        }
        pppppplVar22 = pppppplVar18 + 2;
        local_2f8 = pppppplVar22;
        pppppplStack_2f0 = pppppplVar18;
        if (pppppplVar3 != (longlong ******)0x0) {
          LOCK();
          pppppplVar2 = pppppplVar3 + 1;
          iVar10 = *(int *)pppppplVar2;
          *(int *)pppppplVar2 = *(int *)pppppplVar2 + -1;
          UNLOCK();
          if (iVar10 == 1) {
            (*(code *)**pppppplVar3)(pppppplVar3);
            LOCK();
            piVar4 = (int *)((longlong)pppppplVar3 + 0xc);
            iVar10 = *piVar4;
            *piVar4 = *piVar4 + -1;
            UNLOCK();
            if (iVar10 == 1) {
              (*(code *)(*pppppplVar3)[1])(pppppplVar3);
            }
          }
        }
        *(uint *)((longlong)pppppplVar18 + 0x34) = (cVar24 == 'S') + 8;
        pppppplVar18[7] = (longlong *****)0x1;
        local_338 = (longlong *******)0x0;
        plStack_330 = (longlong *)0x0;
        local_328 = 0;
        uStack_320 = 0;
        pppppppuVar19 = &local_318;
        if (7 < uStack_300) {
          pppppppuVar19 = local_318;
        }
        FUN_140003b50(&local_338,pppppppuVar19,uVar25 != 0);
        ppppppplVar20 = (longlong *******)&local_338;
        if (7 < uStack_320) {
          ppppppplVar20 = local_338;
        }
        uVar8 = FUN_14006e9d0(ppppppplVar20);
        *(undefined4 *)(pppppplVar18 + 9) = uVar8;
        FUN_140002a40(&local_338);
        local_338 = (longlong *******)0x0;
        plStack_330 = (longlong *)0x0;
        local_328 = 0;
        uStack_320 = 0;
        if (local_308 == 0) goto LAB_140089522;
        pppppppuVar19 = &local_318;
        if (7 < uStack_300) {
          pppppppuVar19 = local_318;
        }
        FUN_140003b50(&local_338,(longlong)pppppppuVar19 + 2,local_308 != 1);
        ppppppplVar20 = (longlong *******)&local_338;
        if (7 < uStack_320) {
          ppppppplVar20 = local_338;
        }
        uVar8 = FUN_14006e9d0(ppppppplVar20);
        *(undefined4 *)((longlong)pppppplVar18 + 0x4c) = uVar8;
        FUN_140002a40(&local_338);
        if ((*(int *)((longlong)pppppplVar18 + 0x34) == 9) || (*(uint *)(param_1 + 0xa0) < 8)) {
          local_350 = 0;
          local_348 = 0;
          local_360 = (undefined8 *******)0x0;
          uStack_358 = 0;
          if (*(char *)(param_1 + 0xa4) != '\0') {
            if (local_308 < 2) goto LAB_140089522;
            pppppppuVar19 = &local_318;
            if (7 < uStack_300) {
              pppppppuVar19 = local_318;
            }
            FUN_140003b50(&local_360,(longlong)pppppppuVar19 + 4,local_308 != 2);
            local_338 = (longlong *******)0x0;
            plStack_330 = (longlong *)0x0;
            local_328 = 0;
            uStack_320 = 0;
            if (local_308 < 3) {
                    /* WARNING: Subroutine does not return */
              FUN_140008620();
            }
            pppppppuVar19 = &local_318;
            if (7 < uStack_300) {
              pppppppuVar19 = local_318;
            }
            FUN_140003b50(&local_338,(longlong)pppppppuVar19 + 6,local_308 != 3);
            pppppppuVar19 = &local_360;
            if (7 < local_348) {
              pppppppuVar19 = local_360;
            }
            iVar10 = FUN_14006e9d0(pppppppuVar19);
            ppppppplVar20 = (longlong *******)&local_338;
            if (7 < uStack_320) {
              ppppppplVar20 = local_338;
            }
            iVar11 = FUN_14006e9d0(ppppppplVar20);
            *(int *)(pppppplVar18 + 10) = iVar11 + iVar10 * 0x24;
            FUN_140002a40(&local_338);
            FUN_140002a40(&local_360);
            bVar26 = true;
            goto LAB_140087845;
          }
          if (local_308 < 2) goto LAB_140089522;
          pppppppuVar19 = &local_318;
          if (7 < uStack_300) {
            pppppppuVar19 = local_318;
          }
          FUN_140003b50(&local_360,(longlong)pppppppuVar19 + 4,local_308 != 2);
          pppppppuVar19 = &local_360;
          if (7 < local_348) {
            pppppppuVar19 = local_360;
          }
          uVar8 = FUN_14006e9d0(pppppppuVar19);
          *(undefined4 *)(pppppplVar18 + 10) = uVar8;
          FUN_140002a40(&local_360);
        }
        bVar26 = true;
        goto LAB_140087845;
      }
    }
    else if (((7 < *(uint *)(param_1 + 0xa0)) || (3 < uVar25)) && (2 < uVar25)) {
      *(undefined4 *)((longlong)pppppplVar22 + 0x24) = 7;
      local_338 = (longlong *******)0x0;
      plStack_330 = (longlong *)0x0;
      local_328 = 0;
      uStack_320 = 0;
      pppppppuVar19 = &local_318;
      if (7 < uStack_300) {
        pppppppuVar19 = local_318;
      }
      FUN_140003b50(&local_338,pppppppuVar19,uVar25 != 0);
      ppppppplVar20 = (longlong *******)&local_338;
      if (7 < uStack_320) {
        ppppppplVar20 = local_338;
      }
      uVar8 = FUN_14006e9d0(ppppppplVar20);
      *(undefined4 *)(pppppplVar22 + 7) = uVar8;
      FUN_140002a40(&local_338);
      local_338 = (longlong *******)0x0;
      plStack_330 = (longlong *)0x0;
      local_328 = 0;
      uStack_320 = 0;
      if (local_308 == 0) goto LAB_140089522;
      pppppppuVar19 = &local_318;
      if (7 < uStack_300) {
        pppppppuVar19 = local_318;
      }
      FUN_140003b50(&local_338,(longlong)pppppppuVar19 + 2,local_308 != 1);
      ppppppplVar20 = (longlong *******)&local_338;
      if (7 < uStack_320) {
        ppppppplVar20 = local_338;
      }
      uVar8 = FUN_14006e9d0(ppppppplVar20);
      *(undefined4 *)((longlong)pppppplVar22 + 0x3c) = uVar8;
      FUN_140002a40(&local_338);
      iVar10 = *(int *)(param_1 + 0x9c);
      *(int *)(pppppplVar22 + 0x12) = iVar10;
      if ((iVar10 == 1) || (iVar10 - 2U < 5)) {
        lVar12 = 2;
        *(undefined4 *)((longlong)pppppplVar22 + 0x2c) = 2;
        if ((cVar24 == 'S') || (*(uint *)(param_1 + 0xa0) < 8)) {
          lVar12 = 3;
        }
        pppppppuVar19 = &local_318;
        if (7 < uStack_300) {
          pppppppuVar19 = local_318;
        }
        if (*(short *)((longlong)pppppppuVar19 +
                      ((ulonglong)(*(char *)(param_1 + 0xa4) != '\0') + lVar12) * 2) == 0x49) {
          *(undefined4 *)(pppppplVar22 + 6) = 1;
        }
        *(undefined4 *)((longlong)pppppplVar22 + 0x94) = 5;
        *(undefined4 *)(pppppplVar22 + 10) = *(undefined4 *)(param_1 + 0x98);
        puVar13 = *(undefined8 **)(param_1 + 0x40);
        if (puVar13 == *(undefined8 **)(param_1 + 0x48)) {
          FUN_1400209b0(param_1 + 0x38,puVar13,&local_2f8);
          pppppplVar22 = local_2f8;
        }
        else {
          *puVar13 = 0;
          puVar13[1] = 0;
          if (pppppplStack_2f0 != (longlong ******)0x0) {
            LOCK();
            *(int *)(pppppplStack_2f0 + 1) = *(int *)(pppppplStack_2f0 + 1) + 1;
            UNLOCK();
          }
          *puVar13 = pppppplVar22;
          puVar13[1] = pppppplStack_2f0;
          *(longlong *)(param_1 + 0x40) = *(longlong *)(param_1 + 0x40) + 0x10;
        }
        *(undefined4 *)(param_1 + 0x9c) = 7;
        uVar25 = local_308;
        goto LAB_140088416;
      }
    }
    break;
  case 'T':
    if (7 < *(uint *)(param_1 + 0xa0)) goto switchD_14008782e_caseD_44;
switchD_14008782e_caseD_43:
    if (local_368 == '\0') {
      if (uVar25 < 4) break;
      uVar9 = 0xc;
      if (cVar24 == 'C') {
        uVar9 = 10;
      }
      *(undefined4 *)((longlong)pppppplVar22 + 0x24) = uVar9;
      *(undefined4 *)(pppppplVar22 + 5) = 1;
      local_360 = (undefined8 *******)0x0;
      uStack_358 = 0;
      local_350 = 0;
      local_348 = 0;
      pppppppuVar19 = &local_318;
      if (7 < uStack_300) {
        pppppppuVar19 = local_318;
      }
      FUN_140003b50(&local_360,pppppppuVar19,uVar25 != 0);
      pppppppuVar19 = &local_360;
      if (7 < local_348) {
        pppppppuVar19 = local_360;
      }
      uVar9 = FUN_14006e9d0(pppppppuVar19);
      *(undefined4 *)(pppppplVar22 + 7) = uVar9;
      FUN_140002a40(&local_360);
      local_360 = (undefined8 *******)0x0;
      uStack_358 = 0;
      local_350 = 0;
      local_348 = 0;
      if (local_308 == 0) {
LAB_140089522:
                    /* WARNING: Subroutine does not return */
        FUN_140008620();
      }
      pppppppuVar19 = &local_318;
      if (7 < uStack_300) {
        pppppppuVar19 = local_318;
      }
      FUN_140003b50(&local_360,(longlong)pppppppuVar19 + 2,local_308 != 1);
      pppppppuVar19 = &local_360;
      if (7 < local_348) {
        pppppppuVar19 = local_360;
      }
      uVar9 = FUN_14006e9d0(pppppppuVar19);
      *(undefined4 *)((longlong)pppppplVar22 + 0x3c) = uVar9;
      FUN_140002a40(&local_360);
      if (*(char *)(param_1 + 0xa4) == '\0') {
        local_360 = (undefined8 *******)0x0;
        uStack_358 = 0;
        local_350 = 0;
        local_348 = 0;
        if (local_308 < 2) goto LAB_140089522;
        pppppppuVar19 = &local_318;
        if (7 < uStack_300) {
          pppppppuVar19 = local_318;
        }
        FUN_140003b50(&local_360,(longlong)pppppppuVar19 + 4,local_308 != 2);
        pppppppuVar19 = &local_360;
        if (7 < local_348) {
          pppppppuVar19 = local_360;
        }
        uVar9 = FUN_14006e9d0(pppppppuVar19);
        *(undefined4 *)(pppppplVar22 + 8) = uVar9;
        ppppppplVar20 = (longlong *******)&local_360;
      }
      else {
        local_338 = (longlong *******)0x0;
        plStack_330 = (longlong *)0x0;
        local_328 = 0;
        uStack_320 = 0;
        if (local_308 < 2) goto LAB_140089522;
        pppppppuVar19 = &local_318;
        if (7 < uStack_300) {
          pppppppuVar19 = local_318;
        }
        FUN_140003b50(&local_338,(longlong)pppppppuVar19 + 4,local_308 != 2);
        local_360 = (undefined8 *******)0x0;
        uStack_358 = 0;
        local_350 = 0;
        local_348 = 0;
        if (local_308 < 3) {
                    /* WARNING: Subroutine does not return */
          FUN_140008620();
        }
        pppppppuVar19 = &local_318;
        if (7 < uStack_300) {
          pppppppuVar19 = local_318;
        }
        FUN_140003b50(&local_360,(longlong)pppppppuVar19 + 6,local_308 != 3);
        pppppppuVar19 = &local_360;
        if (7 < local_348) {
          pppppppuVar19 = local_360;
        }
        iVar10 = FUN_14006e9d0(pppppppuVar19);
        ppppppplVar20 = (longlong *******)&local_338;
        if (7 < uStack_320) {
          ppppppplVar20 = local_338;
        }
        iVar11 = FUN_14006e9d0(ppppppplVar20);
        *(int *)(pppppplVar22 + 8) = iVar10 + iVar11 * 0x24;
        FUN_140002a40(&local_360);
        ppppppplVar20 = (longlong *******)&local_338;
      }
      FUN_140002a40(ppppppplVar20);
      uVar25 = (ulonglong)(*(char *)(param_1 + 0xa4) != '\0') + 3;
      local_360 = (undefined8 *******)0x0;
      uStack_358 = 0;
      local_350 = 0;
      local_348 = 0;
      if (local_308 < uVar25) goto LAB_140089522;
      pppppppuVar19 = &local_318;
      if (7 < uStack_300) {
        pppppppuVar19 = local_318;
      }
      FUN_140003b50(&local_360,(longlong)pppppppuVar19 + uVar25 * 2,local_308 != uVar25);
      pppppppuVar19 = &local_360;
      if (7 < local_348) {
        pppppppuVar19 = local_360;
      }
      uVar9 = FUN_14006e9d0(pppppppuVar19);
      *(undefined4 *)((longlong)pppppplVar22 + 0x34) = uVar9;
      FUN_140002a40(&local_360);
      if (*(int *)(param_1 + 0xa0) != 4) {
        if (*(int *)(param_1 + 0xa0) == 5) {
          switch(*(undefined4 *)((longlong)pppppplVar22 + 0x34)) {
          default:
            goto switchD_140088ca4_caseD_0;
          case 1:
            break;
          case 2:
            goto switchD_140088ca4_caseD_2;
          case 3:
            goto switchD_140088ca4_caseD_3;
          case 4:
            uVar8 = 0xc;
            break;
          case 5:
            goto switchD_140088ca4_caseD_4;
          case 6:
            goto switchD_140088ca4_caseD_5;
          case 7:
            uVar8 = 0xd;
            break;
          case 8:
            goto switchD_140088ca4_caseD_6;
          case 9:
            goto switchD_140088ca4_caseD_7;
          case 10:
            goto switchD_140088ca4_caseD_8;
          case 0xb:
            goto switchD_140088ca4_caseD_a;
          case 0xc:
            goto switchD_140088ca4_caseD_b;
          case 0x23:
            goto switchD_140088ca4_caseD_23;
          }
        }
        else {
          uVar8 = FUN_14004b0f0();
        }
        goto switchD_140088ca4_caseD_1;
      }
      switch(*(undefined4 *)((longlong)pppppplVar22 + 0x34)) {
      default:
switchD_140088ca4_caseD_0:
        uVar8 = 0;
        break;
      case 1:
        break;
      case 2:
switchD_140088ca4_caseD_2:
        uVar8 = 2;
        break;
      case 3:
switchD_140088ca4_caseD_3:
        uVar8 = 3;
        break;
      case 4:
switchD_140088ca4_caseD_4:
        uVar8 = 4;
        break;
      case 5:
switchD_140088ca4_caseD_5:
        uVar8 = 5;
        break;
      case 6:
switchD_140088ca4_caseD_6:
        uVar8 = 6;
        break;
      case 7:
switchD_140088ca4_caseD_7:
        uVar8 = 7;
        break;
      case 8:
switchD_140088ca4_caseD_8:
        uVar8 = 8;
        break;
      case 10:
switchD_140088ca4_caseD_a:
        uVar8 = 10;
        goto LAB_140088d35;
      case 0xb:
switchD_140088ca4_caseD_b:
        uVar8 = 0xb;
        break;
      case 0x23:
switchD_140088ca4_caseD_23:
        uVar8 = 0x23;
      }
switchD_140088ca4_caseD_1:
LAB_140088d35:
      *(undefined4 *)((longlong)pppppplVar22 + 0x34) = uVar8;
      if (*(uint *)(param_1 + 0xa0) < 8) {
        if (cVar24 == 'C') {
          *(undefined4 *)(pppppplVar22 + 6) = 2;
        }
        bVar26 = true;
      }
      else {
        uVar25 = (ulonglong)(*(char *)(param_1 + 0xa4) != '\0') + 5;
        local_2c8 = (undefined8 *******)0x0;
        uStack_2c0 = 0;
        local_2b8 = 0;
        local_2b0 = 0;
        if (local_308 < uVar25) {
                    /* WARNING: Subroutine does not return */
          FUN_140008620();
        }
        lVar12 = -1;
        if (local_308 - uVar25 != -1) {
          lVar12 = local_308 - uVar25;
        }
        pppppppuVar19 = &local_318;
        if (7 < uStack_300) {
          pppppppuVar19 = local_318;
        }
        FUN_140003b50(&local_2c8,(longlong)pppppppuVar19 + uVar25 * 2,lVar12);
        pppppppuVar19 = &local_2c8;
        if (7 < local_2b0) {
          pppppppuVar19 = local_2c8;
        }
        if (local_2b8 == 1) {
          psVar21 = &DAT_14038ac74;
          lVar12 = 1;
          do {
            if (*(short *)((longlong)pppppppuVar19 + -0x14038ac74 + (longlong)psVar21) != *psVar21)
            goto LAB_140088e00;
            psVar21 = psVar21 + 1;
            lVar12 = lVar12 + -1;
          } while (lVar12 != 0);
          *(undefined4 *)((longlong)pppppplVar22 + 0x44) = 0x7fffffff;
          FUN_140002a40(&local_2c8);
          bVar26 = true;
        }
        else {
LAB_140088e00:
          pppppppuVar19 = &local_2c8;
          if (7 < local_2b0) {
            pppppppuVar19 = local_2c8;
          }
          uVar8 = FUN_1402a8c84(pppppppuVar19);
          *(undefined4 *)((longlong)pppppplVar22 + 0x44) = uVar8;
          FUN_140002a40(&local_2c8);
          bVar26 = true;
        }
      }
    }
    else if (cVar7 == '\0') {
LAB_140087842:
      bVar26 = false;
    }
    else {
      iVar10 = *(int *)(*(longlong *)(param_1 + 0xb0) + 0x24);
      if (iVar10 == 10) {
        *(undefined4 *)((longlong)pppppplVar22 + 0x24) = 10;
        if (2 < uVar25) {
          local_360 = (undefined8 *******)0x0;
          uStack_358 = 0;
          local_350 = 0;
          local_348 = 0;
          pppppppuVar19 = &local_318;
          if (7 < uStack_300) {
            pppppppuVar19 = local_318;
          }
          FUN_140003b50(&local_360,pppppppuVar19,uVar25 != 0);
          pppppppuVar19 = &local_360;
          if (7 < local_348) {
            pppppppuVar19 = local_360;
          }
          uVar8 = FUN_14006e9d0(pppppppuVar19);
          *(undefined4 *)(pppppplVar22 + 7) = uVar8;
          FUN_140002a40(&local_360);
          local_360 = (undefined8 *******)0x0;
          uStack_358 = 0;
          local_350 = 0;
          local_348 = 0;
          if (local_308 == 0) goto LAB_140089522;
          pppppppuVar19 = &local_318;
          if (7 < uStack_300) {
            pppppppuVar19 = local_318;
          }
          FUN_140003b50(&local_360,(longlong)pppppppuVar19 + 2,local_308 != 1);
          pppppppuVar19 = &local_360;
          if (7 < local_348) {
            pppppppuVar19 = local_360;
          }
          uVar8 = FUN_14006e9d0(pppppppuVar19);
          *(undefined4 *)((longlong)pppppplVar22 + 0x3c) = uVar8;
          FUN_140002a40(&local_360);
          if (*(char *)(param_1 + 0xa4) == '\0') {
            local_360 = (undefined8 *******)0x0;
            uStack_358 = 0;
            local_350 = 0;
            local_348 = 0;
            if (local_308 < 2) goto LAB_140089522;
            pppppppuVar19 = &local_318;
            if (7 < uStack_300) {
              pppppppuVar19 = local_318;
            }
            FUN_140003b50(&local_360,(longlong)pppppppuVar19 + 4,local_308 != 2);
            pppppppuVar19 = &local_360;
            if (7 < local_348) {
              pppppppuVar19 = local_360;
            }
            uVar8 = FUN_14006e9d0(pppppppuVar19);
            *(undefined4 *)(pppppplVar22 + 8) = uVar8;
            FUN_140002a40();
          }
          else {
            local_338 = (longlong *******)0x0;
            plStack_330 = (longlong *)0x0;
            local_328 = 0;
            uStack_320 = 0;
            if (local_308 < 2) goto LAB_140089522;
            pppppppuVar19 = &local_318;
            if (7 < uStack_300) {
              pppppppuVar19 = local_318;
            }
            FUN_140003b50(&local_338,(longlong)pppppppuVar19 + 4,local_308 != 2);
            local_360 = (undefined8 *******)0x0;
            uStack_358 = 0;
            local_350 = 0;
            local_348 = 0;
            if (local_308 < 3) {
                    /* WARNING: Subroutine does not return */
              FUN_140008620();
            }
            pppppppuVar19 = &local_318;
            if (7 < uStack_300) {
              pppppppuVar19 = local_318;
            }
            FUN_140003b50(&local_360,(longlong)pppppppuVar19 + 6,local_308 != 3);
            pppppppuVar19 = &local_360;
            if (7 < local_348) {
              pppppppuVar19 = local_360;
            }
            iVar10 = FUN_14006e9d0(pppppppuVar19);
            ppppppplVar20 = (longlong *******)&local_338;
            if (7 < uStack_320) {
              ppppppplVar20 = local_338;
            }
            iVar11 = FUN_14006e9d0(ppppppplVar20);
            *(int *)(pppppplVar22 + 8) = iVar10 + iVar11 * 0x24;
            FUN_140002a40(&local_360);
            FUN_140002a40();
          }
        }
        if (*(uint *)(param_1 + 0xa0) < 8) {
          *(uint *)(pppppplVar22 + 5) = (cVar23 == 'c') + 2;
          bVar26 = false;
        }
        else {
LAB_140089302:
          *(undefined4 *)(pppppplVar22 + 5) = 3;
          bVar26 = false;
        }
      }
      else {
        if ((iVar10 != 0xc) || (7 < *(uint *)(param_1 + 0xa0))) goto LAB_140087842;
        if (uVar25 < 3) break;
        *(undefined4 *)((longlong)pppppplVar22 + 0x24) = 0xc;
        *(undefined4 *)(pppppplVar22 + 5) = 3;
        local_360 = (undefined8 *******)0x0;
        uStack_358 = 0;
        local_350 = 0;
        local_348 = 0;
        pppppppuVar19 = &local_318;
        if (7 < uStack_300) {
          pppppppuVar19 = local_318;
        }
        FUN_140003b50(&local_360,pppppppuVar19,uVar25 != 0);
        pppppppuVar19 = &local_360;
        if (7 < local_348) {
          pppppppuVar19 = local_360;
        }
        uVar8 = FUN_14006e9d0(pppppppuVar19);
        *(undefined4 *)(pppppplVar22 + 7) = uVar8;
        FUN_140002a40(&local_360);
        local_360 = (undefined8 *******)0x0;
        uStack_358 = 0;
        local_350 = 0;
        local_348 = 0;
        if (local_308 == 0) goto LAB_140089522;
        pppppppuVar19 = &local_318;
        if (7 < uStack_300) {
          pppppppuVar19 = local_318;
        }
        FUN_140003b50(&local_360,(longlong)pppppppuVar19 + 2,local_308 != 1);
        pppppppuVar19 = &local_360;
        if (7 < local_348) {
          pppppppuVar19 = local_360;
        }
        uVar8 = FUN_14006e9d0(pppppppuVar19);
        *(undefined4 *)((longlong)pppppplVar22 + 0x3c) = uVar8;
        FUN_140002a40(&local_360);
        if (*(char *)(param_1 + 0xa4) == '\0') {
          local_360 = (undefined8 *******)0x0;
          uStack_358 = 0;
          local_350 = 0;
          local_348 = 0;
          if (local_308 < 2) goto LAB_140089522;
          pppppppuVar19 = &local_318;
          if (7 < uStack_300) {
            pppppppuVar19 = local_318;
          }
          FUN_140003b50(&local_360,(longlong)pppppppuVar19 + 4,local_308 != 2);
          pppppppuVar19 = &local_360;
          if (7 < local_348) {
            pppppppuVar19 = local_360;
          }
          uVar8 = FUN_14006e9d0(pppppppuVar19);
          *(undefined4 *)(pppppplVar22 + 8) = uVar8;
        }
        else {
          local_338 = (longlong *******)0x0;
          plStack_330 = (longlong *)0x0;
          local_328 = 0;
          uStack_320 = 0;
          if (local_308 < 2) goto LAB_140089522;
          pppppppuVar19 = &local_318;
          if (7 < uStack_300) {
            pppppppuVar19 = local_318;
          }
          FUN_140003b50(&local_338,(longlong)pppppppuVar19 + 4,local_308 != 2);
          local_360 = (undefined8 *******)0x0;
          uStack_358 = 0;
          local_350 = 0;
          local_348 = 0;
          if (local_308 < 3) {
                    /* WARNING: Subroutine does not return */
            FUN_140008620();
          }
          pppppppuVar19 = &local_318;
          if (7 < uStack_300) {
            pppppppuVar19 = local_318;
          }
          FUN_140003b50(&local_360,(longlong)pppppppuVar19 + 6,local_308 != 3);
          pppppppuVar19 = &local_360;
          if (7 < local_348) {
            pppppppuVar19 = local_360;
          }
          iVar10 = FUN_14006e9d0(pppppppuVar19);
          ppppppplVar20 = (longlong *******)&local_338;
          if (7 < uStack_320) {
            ppppppplVar20 = local_338;
          }
          iVar11 = FUN_14006e9d0(ppppppplVar20);
          *(int *)(pppppplVar22 + 8) = iVar10 + iVar11 * 0x24;
          FUN_140002a40(&local_360);
        }
LAB_14008909c:
        FUN_140002a40();
        bVar26 = false;
      }
    }
LAB_140087845:
    iVar10 = *(int *)((longlong)pppppplVar22 + 0x24);
    if (iVar10 != 0) {
      if (iVar10 == 6) {
        if (*(int *)(pppppplVar22 + 5) == 5) goto LAB_140089380;
      }
      else {
        if (iVar10 == 5) {
          iVar10 = *(int *)(pppppplVar22 + 5);
joined_r0x00014008937e:
          if (iVar10 != 5) goto LAB_140089387;
        }
        else if (iVar10 == 8) {
          iVar10 = *(int *)(pppppplVar22 + 5);
          if (iVar10 != 5) {
joined_r0x000140089366:
            if (iVar10 != 6) goto LAB_140089387;
          }
        }
        else if (iVar10 == 9) {
          if (*(int *)(pppppplVar22 + 5) != 5) {
            iVar10 = *(int *)(pppppplVar22 + 5);
            goto joined_r0x000140089366;
          }
        }
        else if ((iVar10 != 10) || (*(int *)(pppppplVar22 + 5) != 5)) {
          if (iVar10 != 0xc) goto LAB_140089387;
          iVar10 = *(int *)(pppppplVar22 + 5);
          goto joined_r0x00014008937e;
        }
LAB_140089380:
        *(undefined4 *)((longlong)pppppplVar22 + 0x94) = 10;
      }
LAB_140089387:
      if (*(int *)((longlong)pppppplVar22 + 0x24) == 7) {
        *(undefined4 *)((longlong)pppppplVar22 + 0x94) = 5;
      }
      *(undefined4 *)(pppppplVar22 + 10) = *(undefined4 *)(param_1 + 0x98);
      *(undefined4 *)(param_1 + 0x9c) = *(undefined4 *)((longlong)pppppplVar22 + 0x24);
      if (local_368 == '\0') {
        if (bVar26) {
          *(int *)(pppppplVar22 + 0x13) =
               (int)(*(longlong *)(param_1 + 0x40) - *(longlong *)(param_1 + 0x38) >> 4);
          if (pppppplStack_2f0 != (longlong ******)0x0) {
            LOCK();
            *(int *)(pppppplStack_2f0 + 1) = *(int *)(pppppplStack_2f0 + 1) + 1;
            UNLOCK();
          }
          *(longlong *******)(param_1 + 0xb0) = pppppplVar22;
          plVar6 = *(longlong **)(param_1 + 0xb8);
          *(longlong *******)(param_1 + 0xb8) = pppppplStack_2f0;
          if (plVar6 != (longlong *)0x0) {
            LOCK();
            plVar1 = plVar6 + 1;
            lVar12 = *plVar1;
            *(int *)plVar1 = (int)*plVar1 + -1;
            UNLOCK();
            if ((int)lVar12 == 1) {
              (**(code **)*plVar6)(plVar6);
              LOCK();
              piVar4 = (int *)((longlong)plVar6 + 0xc);
              iVar10 = *piVar4;
              *piVar4 = *piVar4 + -1;
              UNLOCK();
              if (iVar10 == 1) {
                (**(code **)(*plVar6 + 8))(plVar6);
              }
            }
          }
          *(undefined1 *)(param_1 + 200) = 1;
        }
      }
      else {
        pppppplVar22[0x11] = *(longlong ******)(*(longlong *)(param_1 + 0xb0) + 0x88);
        *(int *)((longlong)pppppplVar22 + 0x8c) =
             *(int *)((longlong)pppppplVar22 + 0x8c) + local_33c;
        *(longlong ******)(param_1 + 0xc0) = pppppplVar22[0x11];
        *(undefined4 *)(pppppplVar22 + 0x13) = *(undefined4 *)(*(longlong *)(param_1 + 0xb0) + 0x98)
        ;
      }
      puVar13 = *(undefined8 **)(param_1 + 0x40);
      if (puVar13 == *(undefined8 **)(param_1 + 0x48)) {
        FUN_1400209b0(param_1 + 0x38,puVar13,&local_2f8);
      }
      else {
        *puVar13 = 0;
        puVar13[1] = 0;
        if (pppppplStack_2f0 != (longlong ******)0x0) {
          LOCK();
          *(int *)(pppppplStack_2f0 + 1) = *(int *)(pppppplStack_2f0 + 1) + 1;
          UNLOCK();
        }
        *puVar13 = pppppplVar22;
        puVar13[1] = pppppplStack_2f0;
        *(longlong *)(param_1 + 0x40) = *(longlong *)(param_1 + 0x40) + 0x10;
      }
      lVar12 = 1;
      goto LAB_1400894ab;
    }
    break;
  case 'a':
    if (4 < uVar25) {
      *(undefined4 *)((longlong)pppppplVar22 + 0x24) = 7;
      local_338 = (longlong *******)0x0;
      plStack_330 = (longlong *)0x0;
      local_328 = 0;
      uStack_320 = 0;
      pppppppuVar19 = &local_318;
      if (7 < uStack_300) {
        pppppppuVar19 = local_318;
      }
      FUN_140003b50(&local_338,pppppppuVar19,uVar25 != 0);
      ppppppplVar20 = (longlong *******)&local_338;
      if (7 < uStack_320) {
        ppppppplVar20 = local_338;
      }
      uVar8 = FUN_14006e9d0(ppppppplVar20);
      *(undefined4 *)(pppppplVar22 + 7) = uVar8;
      FUN_140002a40(&local_338);
      local_338 = (longlong *******)0x0;
      plStack_330 = (longlong *)0x0;
      local_328 = 0;
      uStack_320 = 0;
      if (local_308 == 0) goto LAB_140089522;
      pppppppuVar19 = &local_318;
      if (7 < uStack_300) {
        pppppppuVar19 = local_318;
      }
      FUN_140003b50(&local_338,(longlong)pppppppuVar19 + 2,local_308 != 1);
      ppppppplVar20 = (longlong *******)&local_338;
      if (7 < uStack_320) {
        ppppppplVar20 = local_338;
      }
      uVar8 = FUN_14006e9d0(ppppppplVar20);
      *(undefined4 *)((longlong)pppppplVar22 + 0x3c) = uVar8;
      FUN_140002a40(&local_338);
      iVar10 = *(int *)(param_1 + 0x9c);
      *(int *)(pppppplVar22 + 0x12) = iVar10;
      if ((iVar10 == 1) || (iVar10 - 2U < 5)) {
        local_2e8 = (undefined8 *******)0x0;
        uStack_2e0 = 0;
        local_2d8 = 0;
        local_2d0 = 0;
        if (local_308 < 2) goto LAB_140089522;
        uVar25 = 2;
        if (local_308 - 2 < 2) {
          uVar25 = local_308 - 2;
        }
        pppppppuVar19 = &local_318;
        if (7 < uStack_300) {
          pppppppuVar19 = local_318;
        }
        FUN_140003b50(&local_2e8,(longlong)pppppppuVar19 + 4,uVar25);
        pppppppuVar19 = &local_2e8;
        if (7 < local_2d0) {
          pppppppuVar19 = local_2e8;
        }
        if (local_2d8 == 2) {
          psVar21 = &DAT_14038ac5c;
          lVar12 = 2;
          do {
            if (*(short *)((longlong)psVar21 + (longlong)pppppppuVar19 + -0x14038ac5c) != *psVar21)
            goto LAB_140087e9f;
            psVar21 = psVar21 + 1;
            lVar12 = lVar12 + -1;
          } while (lVar12 != 0);
          *(undefined4 *)((longlong)pppppplVar22 + 0x2c) = 3;
        }
        else {
LAB_140087e9f:
          pppppppuVar19 = &local_2e8;
          if (7 < local_2d0) {
            pppppppuVar19 = local_2e8;
          }
          if (local_2d8 == 2) {
            psVar21 = &DAT_1403513f8;
            lVar12 = 2;
            do {
              if (*(short *)((longlong)psVar21 + (longlong)(pppppppuVar19 + -0x2806a27f)) !=
                  *psVar21) goto LAB_140087ee1;
              psVar21 = psVar21 + 1;
              lVar12 = lVar12 + -1;
            } while (lVar12 != 0);
            *(undefined4 *)((longlong)pppppplVar22 + 0x2c) = 7;
          }
          else {
LAB_140087ee1:
            pppppppuVar19 = &local_2e8;
            if (7 < local_2d0) {
              pppppppuVar19 = local_2e8;
            }
            if (local_2d8 == 2) {
              psVar21 = &DAT_140351400;
              lVar12 = 2;
              do {
                if (*(short *)((longlong)psVar21 + (longlong)(pppppppuVar19 + -0x2806a280)) !=
                    *psVar21) goto LAB_140087f23;
                psVar21 = psVar21 + 1;
                lVar12 = lVar12 + -1;
              } while (lVar12 != 0);
              *(undefined4 *)((longlong)pppppplVar22 + 0x2c) = 8;
            }
            else {
LAB_140087f23:
              pppppppuVar19 = &local_2e8;
              if (7 < local_2d0) {
                pppppppuVar19 = local_2e8;
              }
              if (local_2d8 == 2) {
                psVar21 = &DAT_140351408;
                lVar12 = 2;
                do {
                  if (*(short *)((longlong)psVar21 + (longlong)(pppppppuVar19 + -0x2806a281)) !=
                      *psVar21) goto LAB_140087f62;
                  psVar21 = psVar21 + 1;
                  lVar12 = lVar12 + -1;
                } while (lVar12 != 0);
                *(undefined4 *)((longlong)pppppplVar22 + 0x2c) = 9;
              }
              else {
LAB_140087f62:
                pppppppuVar19 = &local_2e8;
                if (7 < local_2d0) {
                  pppppppuVar19 = local_2e8;
                }
                if (local_2d8 == 2) {
                  psVar21 = &DAT_140351410;
                  lVar12 = 2;
                  do {
                    if (*(short *)((longlong)psVar21 + (longlong)(pppppppuVar19 + -0x2806a282)) !=
                        *psVar21) goto LAB_140087fa1;
                    psVar21 = psVar21 + 1;
                    lVar12 = lVar12 + -1;
                  } while (lVar12 != 0);
                  *(undefined4 *)((longlong)pppppplVar22 + 0x2c) = 10;
                }
                else {
LAB_140087fa1:
                  *(undefined4 *)((longlong)pppppplVar22 + 0x2c) = 2;
                }
              }
            }
          }
        }
        FUN_140002a40();
        pppppppuVar19 = &local_318;
        if (7 < uStack_300) {
          pppppppuVar19 = local_318;
        }
        bVar26 = false;
        if (*(short *)(pppppppuVar19 + 1) == 0x49) {
          *(undefined4 *)(pppppplVar22 + 6) = 1;
        }
        goto LAB_140087845;
      }
    }
    break;
  case 'c':
    *(undefined4 *)((longlong)pppppplVar22 + 0x24) = 0xb;
    goto switchD_14008782e_caseD_44;
  case 'd':
    if (uVar25 < 2) break;
    *(undefined4 *)((longlong)pppppplVar22 + 0x24) = 4;
    local_338 = (longlong *******)0x0;
    plStack_330 = (longlong *)0x0;
    local_328 = 0;
    uStack_320 = 0;
    pppppppuVar19 = &local_318;
    if (7 < uStack_300) {
      pppppppuVar19 = local_318;
    }
    FUN_140003b50(&local_338,pppppppuVar19,uVar25 != 0);
    ppppppplVar20 = (longlong *******)&local_338;
    if (7 < uStack_320) {
      ppppppplVar20 = local_338;
    }
    uVar8 = FUN_14006e9d0(ppppppplVar20);
    *(undefined4 *)(pppppplVar22 + 7) = uVar8;
    FUN_140002a40(&local_338);
    local_338 = (longlong *******)0x0;
    plStack_330 = (longlong *)0x0;
    local_328 = 0;
    uStack_320 = 0;
    if (local_308 == 0) goto LAB_140089522;
    pppppppuVar19 = &local_318;
    if (7 < uStack_300) {
      pppppppuVar19 = local_318;
    }
    FUN_140003b50(&local_338,(longlong)pppppppuVar19 + 2,local_308 != 1);
    ppppppplVar20 = (longlong *******)&local_338;
    if (7 < uStack_320) {
      ppppppplVar20 = local_338;
    }
    uVar8 = FUN_14006e9d0(ppppppplVar20);
    *(undefined4 *)((longlong)pppppplVar22 + 0x3c) = uVar8;
    goto LAB_14008909c;
  case 'f':
    if (uVar25 < 3) break;
    *(undefined4 *)((longlong)pppppplVar22 + 0x24) = 3;
    local_338 = (longlong *******)0x0;
    plStack_330 = (longlong *)0x0;
    local_328 = 0;
    uStack_320 = 0;
    pppppppuVar19 = &local_318;
    if (7 < uStack_300) {
      pppppppuVar19 = local_318;
    }
    FUN_140003b50(&local_338,pppppppuVar19,uVar25 != 0);
    ppppppplVar20 = (longlong *******)&local_338;
    if (7 < uStack_320) {
      ppppppplVar20 = local_338;
    }
    uVar8 = FUN_14006e9d0(ppppppplVar20);
    *(undefined4 *)(pppppplVar22 + 7) = uVar8;
    FUN_140002a40(&local_338);
    local_338 = (longlong *******)0x0;
    plStack_330 = (longlong *)0x0;
    local_328 = 0;
    uStack_320 = 0;
    if (local_308 == 0) goto LAB_140089522;
    pppppppuVar19 = &local_318;
    if (7 < uStack_300) {
      pppppppuVar19 = local_318;
    }
    FUN_140003b50(&local_338,(longlong)pppppppuVar19 + 2,local_308 != 1);
    ppppppplVar20 = (longlong *******)&local_338;
    if (7 < uStack_320) {
      ppppppplVar20 = local_338;
    }
    uVar8 = FUN_14006e9d0(ppppppplVar20);
    *(undefined4 *)((longlong)pppppplVar22 + 0x3c) = uVar8;
    FUN_140002a40(&local_338);
    pppppppuVar19 = &local_318;
    if (7 < uStack_300) {
      pppppppuVar19 = local_318;
    }
    if (*(short *)((longlong)pppppppuVar19 + 4) == 0x4c) {
      *(undefined4 *)((longlong)pppppplVar22 + 0x2c) = 5;
      bVar26 = false;
    }
    else {
      uVar8 = 6;
      if (*(short *)((longlong)pppppppuVar19 + 4) != 0x52) {
        uVar8 = 1;
      }
      *(undefined4 *)((longlong)pppppplVar22 + 0x2c) = uVar8;
      bVar26 = false;
    }
    goto LAB_140087845;
  case 'h':
  case 's':
    if (local_368 == '\0') {
      if (1 < uVar25) {
        *(uint *)((longlong)pppppplVar22 + 0x24) = (cVar24 == 's') + 5;
        *(undefined4 *)(pppppplVar22 + 5) = 1;
        local_338 = (longlong *******)0x0;
        plStack_330 = (longlong *)0x0;
        local_328 = 0;
        uStack_320 = 0;
        pppppppuVar19 = &local_318;
        if (7 < uStack_300) {
          pppppppuVar19 = local_318;
        }
        FUN_140003b50(&local_338,pppppppuVar19,uVar25 != 0);
        ppppppplVar20 = (longlong *******)&local_338;
        if (7 < uStack_320) {
          ppppppplVar20 = local_338;
        }
        uVar8 = FUN_14006e9d0(ppppppplVar20);
        *(undefined4 *)(pppppplVar22 + 7) = uVar8;
        FUN_140002a40(&local_338);
        local_338 = (longlong *******)0x0;
        plStack_330 = (longlong *)0x0;
        local_328 = 0;
        uStack_320 = 0;
        if (local_308 == 0) goto LAB_140089522;
        pppppppuVar19 = &local_318;
        if (7 < uStack_300) {
          pppppppuVar19 = local_318;
        }
        FUN_140003b50(&local_338,(longlong)pppppppuVar19 + 2,local_308 != 1);
        ppppppplVar20 = (longlong *******)&local_338;
        if (7 < uStack_320) {
          ppppppplVar20 = local_338;
        }
        uVar8 = FUN_14006e9d0(ppppppplVar20);
        *(undefined4 *)((longlong)pppppplVar22 + 0x3c) = uVar8;
        FUN_140002a40(&local_338);
        bVar26 = true;
        goto LAB_140087845;
      }
      break;
    }
    if (cVar7 != '\0') {
      iVar10 = *(int *)(*(longlong *)(param_1 + 0xb0) + 0x24);
      if (iVar10 == 5) {
        *(undefined4 *)((longlong)pppppplVar22 + 0x24) = 5;
        *(undefined4 *)(pppppplVar22 + 5) = 2;
        *(undefined4 *)(pppppplVar22 + 7) = *(undefined4 *)(*(longlong *)(param_1 + 0xb0) + 0x38);
        *(undefined4 *)((longlong)pppppplVar22 + 0x3c) =
             *(undefined4 *)(*(longlong *)(param_1 + 0xb0) + 0x3c);
        goto LAB_140087842;
      }
      if (iVar10 != 6) goto LAB_140087842;
      if (uVar25 < 2) break;
      *(undefined4 *)((longlong)pppppplVar22 + 0x24) = 6;
      local_338 = (longlong *******)0x0;
      plStack_330 = (longlong *)0x0;
      local_328 = 0;
      uStack_320 = 0;
      pppppppuVar19 = &local_318;
      if (7 < uStack_300) {
        pppppppuVar19 = local_318;
      }
      FUN_140003b50(&local_338,pppppppuVar19,uVar25 != 0);
      ppppppplVar20 = (longlong *******)&local_338;
      if (7 < uStack_320) {
        ppppppplVar20 = local_338;
      }
      uVar8 = FUN_14006e9d0(ppppppplVar20);
      *(undefined4 *)(pppppplVar22 + 7) = uVar8;
      FUN_140002a40(&local_338);
      local_338 = (longlong *******)0x0;
      plStack_330 = (longlong *)0x0;
      local_328 = 0;
      uStack_320 = 0;
      if (local_308 == 0) goto LAB_140089522;
      pppppppuVar19 = &local_318;
      if (7 < uStack_300) {
        pppppppuVar19 = local_318;
      }
      FUN_140003b50(&local_338,(longlong)pppppppuVar19 + 2,local_308 != 1);
      ppppppplVar20 = (longlong *******)&local_338;
      if (7 < uStack_320) {
        ppppppplVar20 = local_338;
      }
      uVar8 = FUN_14006e9d0(ppppppplVar20);
      *(undefined4 *)((longlong)pppppplVar22 + 0x3c) = uVar8;
      FUN_140002a40();
      if (cVar23 != 'c') {
        uVar8 = 4;
        if (local_340 != 'v') {
          uVar8 = 2;
        }
        *(undefined4 *)(pppppplVar22 + 5) = uVar8;
        bVar26 = false;
        goto LAB_140087845;
      }
      goto LAB_140089302;
    }
    goto LAB_140087842;
  case 't':
    if (1 < uVar25) {
      *(undefined4 *)((longlong)pppppplVar22 + 0x24) = 1;
      local_338 = (longlong *******)0x0;
      plStack_330 = (longlong *)0x0;
      local_328 = 0;
      uStack_320 = 0;
      pppppppuVar19 = &local_318;
      if (7 < uStack_300) {
        pppppppuVar19 = local_318;
      }
      FUN_140003b50(&local_338,pppppppuVar19,uVar25 != 0);
      ppppppplVar20 = (longlong *******)&local_338;
      if (7 < uStack_320) {
        ppppppplVar20 = local_338;
      }
      uVar8 = FUN_14006e9d0(ppppppplVar20);
      *(undefined4 *)(pppppplVar22 + 7) = uVar8;
      FUN_140002a40(&local_338);
      local_338 = (longlong *******)0x0;
      plStack_330 = (longlong *)0x0;
      local_328 = 0;
      uStack_320 = 0;
      if (local_308 == 0) goto LAB_140089522;
      pppppppuVar19 = &local_318;
      if (7 < uStack_300) {
        pppppppuVar19 = local_318;
      }
      FUN_140003b50(&local_338,(longlong)pppppppuVar19 + 2,local_308 != 1);
      ppppppplVar20 = (longlong *******)&local_338;
      if (7 < uStack_320) {
        ppppppplVar20 = local_338;
      }
      uVar8 = FUN_14006e9d0(ppppppplVar20);
      *(undefined4 *)((longlong)pppppplVar22 + 0x3c) = uVar8;
      goto LAB_14008909c;
    }
    break;
  case 'x':
    if (2 < uVar25) {
      *(undefined4 *)((longlong)pppppplVar22 + 0x24) = 2;
      local_338 = (longlong *******)0x0;
      plStack_330 = (longlong *)0x0;
      local_328 = 0;
      uStack_320 = 0;
      pppppppuVar19 = &local_318;
      if (7 < uStack_300) {
        pppppppuVar19 = local_318;
      }
      FUN_140003b50(&local_338,pppppppuVar19,uVar25 != 0);
      ppppppplVar20 = (longlong *******)&local_338;
      if (7 < uStack_320) {
        ppppppplVar20 = local_338;
      }
      uVar8 = FUN_14006e9d0(ppppppplVar20);
      *(undefined4 *)(pppppplVar22 + 7) = uVar8;
      FUN_140002a40(&local_338);
      local_338 = (longlong *******)0x0;
      plStack_330 = (longlong *)0x0;
      local_328 = 0;
      uStack_320 = 0;
      if (local_308 == 0) goto LAB_140089522;
      pppppppuVar19 = &local_318;
      if (7 < uStack_300) {
        pppppppuVar19 = local_318;
      }
      FUN_140003b50(&local_338,(longlong)pppppppuVar19 + 2,local_308 != 1);
      ppppppplVar20 = (longlong *******)&local_338;
      if (7 < uStack_320) {
        ppppppplVar20 = local_338;
      }
      uVar8 = FUN_14006e9d0(ppppppplVar20);
      *(undefined4 *)((longlong)pppppplVar22 + 0x3c) = uVar8;
      FUN_140002a40();
      pppppppuVar19 = &local_318;
      if (7 < uStack_300) {
        pppppppuVar19 = local_318;
      }
      switch(*(undefined2 *)((longlong)pppppppuVar19 + 4)) {
      case 0x41:
        *(undefined4 *)((longlong)pppppplVar22 + 0x2c) = 0xb;
        bVar26 = false;
        break;
      default:
        *(undefined4 *)((longlong)pppppplVar22 + 0x2c) = 2;
        bVar26 = false;
        break;
      case 0x43:
        *(undefined4 *)((longlong)pppppplVar22 + 0x2c) = 4;
        bVar26 = false;
        break;
      case 0x44:
        *(undefined4 *)((longlong)pppppplVar22 + 0x2c) = 3;
        bVar26 = false;
        break;
      case 0x49:
        *(undefined4 *)((longlong)pppppplVar22 + 0x2c) = 0xd;
        bVar26 = false;
        break;
      case 0x4c:
        *(undefined4 *)((longlong)pppppplVar22 + 0x2c) = 5;
        bVar26 = false;
        break;
      case 0x4f:
        *(undefined4 *)((longlong)pppppplVar22 + 0x2c) = 0xe;
        bVar26 = false;
        break;
      case 0x52:
        *(undefined4 *)((longlong)pppppplVar22 + 0x2c) = 6;
        bVar26 = false;
        break;
      case 0x57:
        *(undefined4 *)((longlong)pppppplVar22 + 0x2c) = 0xc;
        bVar26 = false;
      }
      goto LAB_140087845;
    }
  }
  lVar12 = 0;
LAB_1400894ab:
  pppppplVar22 = pppppplStack_2f0;
  if (pppppplStack_2f0 != (longlong ******)0x0) {
    LOCK();
    pppppplVar3 = pppppplStack_2f0 + 1;
    iVar10 = *(int *)pppppplVar3;
    *(int *)pppppplVar3 = *(int *)pppppplVar3 + -1;
    UNLOCK();
    if (iVar10 == 1) {
      (*(code *)**pppppplStack_2f0)(pppppplStack_2f0);
      LOCK();
      piVar4 = (int *)((longlong)pppppplVar22 + 0xc);
      iVar10 = *piVar4;
      *piVar4 = *piVar4 + -1;
      UNLOCK();
      if (iVar10 == 1) {
        (*(code *)(*pppppplVar22)[1])(pppppplVar22);
      }
    }
  }
  FUN_140002a40(&local_318);
  return lVar12;
switchD_14008782e_caseD_44:
  goto LAB_140087842;
}


=== ^([0-9']+)([:>])([\S]*)$ @ FUN_1400896f0 1400896f0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Type propagation algorithm not settling */

longlong FUN_1400896f0(longlong param_1,longlong *param_2)

{
  longlong *plVar1;
  longlong ******pppppplVar2;
  longlong ******pppppplVar3;
  int *piVar4;
  longlong *plVar5;
  char cVar6;
  ushort uVar7;
  undefined4 uVar8;
  longlong lVar9;
  undefined8 *puVar10;
  ushort *puVar11;
  char *pcVar12;
  longlong *****ppppplVar13;
  ulonglong uVar14;
  undefined8 *******pppppppuVar15;
  longlong ******pppppplVar16;
  undefined8 *******pppppppuVar17;
  int iVar18;
  ushort *******pppppppuVar19;
  longlong lVar20;
  longlong *******ppppppplVar21;
  short *psVar22;
  char cVar23;
  longlong ******pppppplVar24;
  char cVar25;
  ulonglong uVar26;
  ulonglong uVar27;
  bool bVar28;
  undefined1 auStack_528 [32];
  undefined1 *local_508;
  char local_4f8;
  longlong local_4f0;
  int local_4e8;
  ushort *******local_4e0;
  undefined8 uStack_4d8;
  undefined8 local_4d0;
  ulonglong local_4c8;
  ushort *******local_4c0;
  undefined8 uStack_4b8;
  undefined8 local_4b0;
  ulonglong local_4a8;
  ushort *******local_4a0;
  undefined8 uStack_498;
  undefined8 local_490;
  ulonglong local_488;
  ushort *******local_480;
  undefined8 uStack_478;
  undefined8 local_470;
  ulonglong local_468;
  ushort *******local_460;
  undefined8 uStack_458;
  undefined8 local_450;
  ulonglong local_448;
  ushort *******local_440;
  undefined8 uStack_438;
  undefined8 local_430;
  ulonglong local_428;
  ushort *******local_420;
  undefined8 uStack_418;
  undefined8 local_410;
  ulonglong local_408;
  ushort *******local_400;
  undefined8 uStack_3f8;
  undefined8 local_3f0;
  ulonglong local_3e8;
  ushort *******local_3e0;
  undefined8 uStack_3d8;
  undefined8 local_3d0;
  ulonglong local_3c8;
  ushort *******local_3c0;
  undefined8 uStack_3b8;
  undefined8 local_3b0;
  ulonglong local_3a8;
  ushort *******local_3a0;
  undefined8 uStack_398;
  undefined8 local_390;
  ulonglong local_388;
  ushort *******local_380;
  undefined8 uStack_378;
  undefined8 local_370;
  ulonglong local_368;
  undefined1 local_360 [32];
  longlong *******local_340;
  longlong *plStack_338;
  ulonglong local_330;
  ulonglong uStack_328;
  undefined8 *******local_320;
  longlong *plStack_318;
  ulonglong local_310;
  ulonglong uStack_308;
  longlong ******local_300;
  longlong ******pppppplStack_2f8;
  undefined8 *******local_2f0;
  undefined8 uStack_2e8;
  longlong local_2e0;
  ulonglong local_2d8;
  undefined8 *******local_2d0;
  undefined8 uStack_2c8;
  longlong local_2c0;
  ulonglong local_2b8;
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
  
  local_58 = DAT_1403f19c0 ^ (ulonglong)auStack_528;
  if (param_2[1] - *param_2 >> 5 == 0) {
    return (ulonglong)(uint7)(param_2[1] - *param_2 >> 0xd) << 8;
  }
  local_4f8 = '\0';
  cVar25 = '\0';
  plStack_318 = (longlong *)0x0;
  uVar27 = 0;
  local_310 = 0;
  uVar26 = 7;
  uStack_308 = 7;
  local_320 = (undefined8 *******)0x0;
  local_300 = (longlong ******)0x0;
  pppppplStack_2f8 = (longlong ******)0x0;
  local_4f0 = param_1;
  FUN_14008d090(&local_300);
  FUN_14006e320(local_128,L"^([0-9\']+)([:>])([\\S]*)$");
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
  puVar10 = (undefined8 *)*param_2;
  if (7 < (ulonglong)puVar10[3]) {
    puVar10 = (undefined8 *)*puVar10;
  }
  lVar9 = -1;
  do {
    lVar9 = lVar9 + 1;
  } while (*(short *)((longlong)puVar10 + lVar9 * 2) != 0);
  local_508 = local_2a8;
  cVar6 = FUN_140075190(local_128,0,(longlong)puVar10 + lVar9 * 2,puVar10);
  pppppplVar24 = local_300;
  if (cVar6 != '\0') {
    if ((lStack_1a0 - local_1a8) - 0x60U < 0x18) {
      lVar9 = FUN_14006e230(local_1a8 + 0x48,&local_340);
      lVar9 = *(longlong *)(lVar9 + 0x10);
      FUN_140002a40(&local_340);
      if (lVar9 != 0) {
        puVar10 = (undefined8 *)FUN_14006e230(local_1a8 + 0x30,&local_340);
        plVar5 = puVar10 + 2;
        if (7 < (ulonglong)puVar10[3]) {
          puVar10 = (undefined8 *)*puVar10;
        }
        if (*plVar5 == 1) {
          puVar11 = &DAT_14038a88c;
          lVar9 = 1;
          do {
            uVar7 = *(ushort *)((longlong)puVar10 + -0x14038a88c + (longlong)puVar11);
            if (uVar7 != *puVar11) {
              iVar18 = 1;
              if (uVar7 < *puVar11) {
                iVar18 = -1;
              }
              goto LAB_1400899c4;
            }
            puVar11 = puVar11 + 1;
            lVar9 = lVar9 + -1;
          } while (lVar9 != 0);
          iVar18 = 0;
LAB_1400899c4:
          bVar28 = iVar18 == 0;
        }
        else {
          bVar28 = false;
        }
        local_4f8 = bVar28;
        FUN_140002a40(&local_340);
        pcVar12 = (char *)FUN_14006e230(local_1a8 + 0x48,&local_340);
        if (7 < *(ulonglong *)(pcVar12 + 0x18)) {
          pcVar12 = *(char **)pcVar12;
        }
        cVar25 = *pcVar12;
        FUN_140002a40(&local_340);
        puVar10 = (undefined8 *)FUN_14006e230(local_1a8 + 0x48,local_360);
        local_340 = (undefined8 *******)0x0;
        plStack_338 = (longlong *)0x0;
        local_330 = 0;
        uStack_328 = 0;
        if (puVar10[2] == 0) {
                    /* WARNING: Subroutine does not return */
          FUN_140008620();
        }
        if (7 < (ulonglong)puVar10[3]) {
          puVar10 = (undefined8 *)*puVar10;
        }
        FUN_140003b50(&local_340,(longlong)puVar10 + 2);
        uVar27 = local_330;
        local_320 = local_340;
        plStack_318 = plStack_338;
        local_310 = local_330;
        uStack_308 = uStack_328;
        local_330 = 0;
        uStack_328 = 7;
        local_340 = (longlong *******)((ulonglong)local_340 & 0xffffffffffff0000);
        FUN_140002a40(&local_340);
        FUN_140002a40(local_360);
        puVar10 = (undefined8 *)FUN_14006e230(local_1a8 + 0x18,local_360);
        if (bVar28 == false) {
          ppppplVar13 = (longlong *****)FUN_14008cd20(puVar10);
          pppppplVar24[0x11] = ppppplVar13;
          FUN_140002a40(local_360);
          uVar26 = uStack_308;
          goto LAB_140089c09;
        }
        if (7 < (ulonglong)puVar10[3]) {
          puVar10 = (undefined8 *)*puVar10;
        }
        local_4e8 = FUN_1402a8c84(puVar10);
        FUN_140002a40(local_360);
        uVar26 = uStack_308;
        goto LAB_140089c0b;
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
    FUN_14006e560(local_128);
    lVar9 = 0;
    goto LAB_14008bada;
  }
LAB_140089c09:
LAB_140089c0b:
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
  FUN_14006e560(local_128);
  if ((local_4f8 == '\0') || (cVar6 = *(char *)(param_1 + 200), cVar6 == '\0')) {
    if (*(char *)(param_1 + 200) != '\0') {
      local_340 = (longlong *******)0x0;
      plStack_338 = (longlong *)0x0;
      FUN_14008d250(&local_340);
      *(undefined4 *)((longlong)local_340 + 0x24) =
           *(undefined4 *)(*(longlong *)(param_1 + 0xb0) + 0x24);
      *(undefined4 *)(local_340 + 5) = 7;
      *(undefined4 *)(local_340 + 0x13) = *(undefined4 *)(*(longlong *)(param_1 + 0xb0) + 0x98);
      local_340[0x11] = *(longlong *******)(param_1 + 0xc0);
      *(int *)((longlong)local_340 + 0x8c) = *(int *)((longlong)local_340 + 0x8c) + 1;
      puVar10 = *(undefined8 **)(param_1 + 0x40);
      if (puVar10 == *(undefined8 **)(param_1 + 0x48)) {
        FUN_1400209b0();
      }
      else {
        *puVar10 = 0;
        puVar10[1] = 0;
        if (plStack_338 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_338 + 1) = (int)plStack_338[1] + 1;
          UNLOCK();
        }
        *puVar10 = local_340;
        puVar10[1] = plStack_338;
        *(longlong *)(param_1 + 0x40) = *(longlong *)(param_1 + 0x40) + 0x10;
      }
      plVar5 = plStack_338;
      if (plStack_338 != (longlong *)0x0) {
        LOCK();
        plVar1 = plStack_338 + 1;
        lVar9 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar9 == 1) {
          (**(code **)*plStack_338)(plStack_338);
          LOCK();
          piVar4 = (int *)((longlong)plVar5 + 0xc);
          iVar18 = *piVar4;
          *piVar4 = *piVar4 + -1;
          UNLOCK();
          if (iVar18 == 1) {
            (**(code **)(*plVar5 + 8))(plVar5);
          }
        }
      }
    }
    *(undefined1 *)(param_1 + 200) = 0;
    cVar6 = '\0';
    cVar23 = '\0';
  }
  else {
    iVar18 = *(int *)(*(longlong *)(param_1 + 0xb0) + 0x24);
    cVar23 = cVar25;
    if (iVar18 == 5) {
      cVar25 = 'h';
    }
    else if (iVar18 == 6) {
      cVar25 = 's';
    }
    else if (iVar18 == 8) {
      cVar25 = 'H';
    }
    else if (iVar18 == 9) {
      cVar25 = 'S';
    }
    else if (iVar18 == 10) {
      cVar25 = 'C';
    }
    else {
      cVar25 = '\0';
    }
  }
  switch(cVar25) {
  case 'C':
    if (local_4f8 == '\0') {
      if (7 < uVar27) {
        *(undefined4 *)((longlong)pppppplVar24 + 0x24) = 10;
        *(undefined4 *)(pppppplVar24 + 5) = 1;
        local_3a0 = (ushort *******)0x0;
        uStack_398 = 0;
        local_390 = 0;
        local_388 = 0;
        pppppppuVar17 = &local_320;
        if (7 < uVar26) {
          pppppppuVar17 = local_320;
        }
        FUN_140003b50(&local_3a0,pppppppuVar17,uVar27 != 0);
        pppppppuVar19 = (ushort *******)&local_3a0;
        if (7 < local_388) {
          pppppppuVar19 = local_3a0;
        }
        iVar18 = 0;
        uVar7 = *(ushort *)pppppppuVar19;
        while (uVar7 != 0) {
          if ((uVar7 < 0x30) || (0x39 < *(ushort *)pppppppuVar19)) {
            uVar7 = *(ushort *)pppppppuVar19;
            if ((ushort)(uVar7 - 0x41) < 0x1a) {
              iVar18 = iVar18 * 0x3e + -0x37;
            }
            else {
              if (0x19 < (ushort)(uVar7 - 0x61)) {
                iVar18 = 0;
                break;
              }
              iVar18 = iVar18 * 0x3e + -0x3d;
            }
            iVar18 = iVar18 + (uint)uVar7;
          }
          else {
            iVar18 = iVar18 * 0x3e + -0x30 + (uint)*(ushort *)pppppppuVar19;
          }
          pppppppuVar19 = (ushort *******)((longlong)pppppppuVar19 + 2);
          uVar7 = *(ushort *)pppppppuVar19;
        }
        *(int *)(pppppplVar24 + 7) = iVar18 + -0x10;
        FUN_140002a40(&local_3a0);
        local_340 = (longlong *******)0x0;
        plStack_338 = (longlong *)0x0;
        local_330 = 0;
        uStack_328 = 0;
        if (local_310 == 0) {
LAB_14008bb63:
                    /* WARNING: Subroutine does not return */
          FUN_140008620();
        }
        pppppppuVar17 = &local_320;
        if (7 < uStack_308) {
          pppppppuVar17 = local_320;
        }
        FUN_140003b50(&local_340,(longlong)pppppppuVar17 + 2,local_310 != 1);
        ppppppplVar21 = (longlong *******)&local_340;
        if (7 < uStack_328) {
          ppppppplVar21 = local_340;
        }
        uVar8 = FUN_14006e9d0(ppppppplVar21);
        *(undefined4 *)((longlong)pppppplVar24 + 0x3c) = uVar8;
        FUN_140002a40(&local_340);
        local_340 = (longlong *******)0x0;
        plStack_338 = (longlong *)0x0;
        local_330 = 0;
        uStack_328 = 0;
        if (local_310 < 2) goto LAB_14008bb63;
        uVar27 = 2;
        if (local_310 - 2 < 2) {
          uVar27 = local_310 - 2;
        }
        pppppppuVar17 = &local_320;
        if (7 < uStack_308) {
          pppppppuVar17 = local_320;
        }
        FUN_140003b50(&local_340,(longlong)pppppppuVar17 + 4,uVar27);
        ppppppplVar21 = (longlong *******)&local_340;
        if (7 < uStack_328) {
          ppppppplVar21 = local_340;
        }
        uVar8 = FUN_14006e9d0(ppppppplVar21);
        *(undefined4 *)(pppppplVar24 + 8) = uVar8;
        FUN_140002a40(&local_340);
        local_340 = (longlong *******)0x0;
        plStack_338 = (longlong *)0x0;
        local_330 = 0;
        uStack_328 = 0;
        if (local_310 < 4) goto LAB_14008bb63;
        pppppppuVar17 = &local_320;
        if (7 < uStack_308) {
          pppppppuVar17 = local_320;
        }
        FUN_140003b50(&local_340,pppppppuVar17 + 1,local_310 != 4);
        ppppppplVar21 = (longlong *******)&local_340;
        if (7 < uStack_328) {
          ppppppplVar21 = local_340;
        }
        uVar8 = FUN_14006e9d0(ppppppplVar21);
        uVar8 = FUN_14004b0f0(uVar8);
        *(undefined4 *)((longlong)pppppplVar24 + 0x34) = uVar8;
        FUN_140002a40(&local_340);
        pppppppuVar17 = &local_320;
        if (7 < uStack_308) {
          pppppppuVar17 = local_320;
        }
        if (*(short *)((longlong)pppppppuVar17 + 10) == 0x59) {
          *(undefined4 *)(pppppplVar24 + 6) = 4;
        }
        else {
          pppppppuVar17 = &local_320;
          if (7 < uStack_308) {
            pppppppuVar17 = local_320;
          }
          if (*(short *)((longlong)pppppppuVar17 + 10) == 0x5a) {
            *(undefined4 *)(pppppplVar24 + 6) = 5;
          }
        }
        local_2d0 = (undefined8 *******)0x0;
        uStack_2c8 = 0;
        local_2c0 = 0;
        local_2b8 = 0;
        if (local_310 < 7) goto LAB_14008bb63;
        lVar9 = -1;
        if (local_310 - 7 != -1) {
          lVar9 = local_310 - 7;
        }
        pppppppuVar17 = &local_320;
        if (7 < uStack_308) {
          pppppppuVar17 = local_320;
        }
        FUN_140003b50(&local_2d0,(longlong)pppppppuVar17 + 0xe,lVar9);
        pppppppuVar17 = &local_2d0;
        if (7 < local_2b8) {
          pppppppuVar17 = local_2d0;
        }
        if (local_2c0 == 1) {
          psVar22 = &DAT_14038ac74;
          lVar9 = 1;
          do {
            if (*(short *)((longlong)psVar22 + (longlong)pppppppuVar17 + -0x14038ac74) != *psVar22)
            goto LAB_14008b6f1;
            psVar22 = psVar22 + 1;
            lVar9 = lVar9 + -1;
          } while (lVar9 != 0);
          *(undefined4 *)((longlong)pppppplVar24 + 0x44) = 0x7fffffff;
        }
        else {
LAB_14008b6f1:
          pppppppuVar17 = &local_2d0;
          if (7 < local_2b8) {
            pppppppuVar17 = local_2d0;
          }
          uVar8 = FUN_1402a8c84(pppppppuVar17);
          *(undefined4 *)((longlong)pppppplVar24 + 0x44) = uVar8;
        }
        bVar28 = true;
        FUN_140002a40(&local_2d0);
        param_1 = local_4f0;
        goto LAB_140089e5f;
      }
    }
    else {
      if ((cVar6 == '\0') || (*(int *)(*(longlong *)(param_1 + 0xb0) + 0x24) != 10))
      goto switchD_140089e51_caseD_44;
      if (3 < uVar27) {
        *(undefined4 *)((longlong)pppppplVar24 + 0x24) = 10;
        local_380 = (ushort *******)0x0;
        uStack_378 = 0;
        local_370 = 0;
        local_368 = 0;
        pppppppuVar17 = &local_320;
        if (7 < uVar26) {
          pppppppuVar17 = local_320;
        }
        FUN_140003b50(&local_380,pppppppuVar17,uVar27 != 0);
        pppppppuVar19 = (ushort *******)&local_380;
        if (7 < local_368) {
          pppppppuVar19 = local_380;
        }
        iVar18 = 0;
        uVar7 = *(ushort *)pppppppuVar19;
        while (uVar7 != 0) {
          if ((uVar7 < 0x30) || (0x39 < *(ushort *)pppppppuVar19)) {
            uVar7 = *(ushort *)pppppppuVar19;
            if ((ushort)(uVar7 - 0x41) < 0x1a) {
              iVar18 = iVar18 * 0x3e + -0x37;
            }
            else {
              if (0x19 < (ushort)(uVar7 - 0x61)) {
                iVar18 = 0;
                break;
              }
              iVar18 = iVar18 * 0x3e + -0x3d;
            }
            iVar18 = iVar18 + (uint)uVar7;
          }
          else {
            iVar18 = iVar18 * 0x3e + -0x30 + (uint)*(ushort *)pppppppuVar19;
          }
          pppppppuVar19 = (ushort *******)((longlong)pppppppuVar19 + 2);
          uVar7 = *(ushort *)pppppppuVar19;
        }
        *(int *)(pppppplVar24 + 7) = iVar18 + -0x10;
        FUN_140002a40(&local_380);
        local_340 = (longlong *******)0x0;
        plStack_338 = (longlong *)0x0;
        local_330 = 0;
        uStack_328 = 0;
        if (local_310 == 0) goto LAB_14008bb57;
        pppppppuVar17 = &local_320;
        if (7 < uStack_308) {
          pppppppuVar17 = local_320;
        }
        FUN_140003b50(&local_340,(longlong)pppppppuVar17 + 2,local_310 != 1);
        ppppppplVar21 = (longlong *******)&local_340;
        if (7 < uStack_328) {
          ppppppplVar21 = local_340;
        }
        uVar8 = FUN_14006e9d0(ppppppplVar21);
        *(undefined4 *)((longlong)pppppplVar24 + 0x3c) = uVar8;
        FUN_140002a40(&local_340);
        local_340 = (longlong *******)0x0;
        plStack_338 = (longlong *)0x0;
        local_330 = 0;
        uStack_328 = 0;
        if (local_310 < 2) goto LAB_14008bb57;
        uVar27 = 2;
        if (local_310 - 2 < 2) {
          uVar27 = local_310 - 2;
        }
        pppppppuVar17 = &local_320;
        if (7 < uStack_308) {
          pppppppuVar17 = local_320;
        }
        FUN_140003b50(&local_340,(longlong)pppppppuVar17 + 4,uVar27);
        ppppppplVar21 = (longlong *******)&local_340;
        if (7 < uStack_328) {
          ppppppplVar21 = local_340;
        }
        uVar8 = FUN_14006e9d0(ppppppplVar21);
        *(undefined4 *)(pppppplVar24 + 8) = uVar8;
        FUN_140002a40(&local_340);
        *(undefined4 *)(pppppplVar24 + 5) = 3;
        bVar28 = false;
        param_1 = local_4f0;
        goto LAB_140089e5f;
      }
    }
    break;
  default:
    goto switchD_140089e51_caseD_44;
  case 'H':
  case 'S':
    if (local_4f8 != '\0') {
      if (cVar6 != '\0') {
        iVar18 = *(int *)(*(longlong *)(param_1 + 0xb0) + 0x24);
        if (iVar18 == 8) {
          *(undefined4 *)((longlong)pppppplVar24 + 0x24) = 8;
          *(undefined4 *)(pppppplVar24 + 7) = *(undefined4 *)(*(longlong *)(param_1 + 0xb0) + 0x38);
          *(undefined4 *)((longlong)pppppplVar24 + 0x3c) =
               *(undefined4 *)(*(longlong *)(param_1 + 0xb0) + 0x3c);
          *(uint *)(pppppplVar24 + 5) = (cVar23 == 'c') + 2;
          bVar28 = false;
          param_1 = param_1;
        }
        else {
          if (iVar18 != 9) goto switchD_140089e51_caseD_44;
          if (uVar27 < 4) break;
          *(undefined4 *)((longlong)pppppplVar24 + 0x24) = 9;
          local_3c0 = (ushort *******)0x0;
          uStack_3b8 = 0;
          local_3b0 = 0;
          local_3a8 = 0;
          pppppppuVar17 = &local_320;
          if (7 < uVar26) {
            pppppppuVar17 = local_320;
          }
          FUN_140003b50(&local_3c0,pppppppuVar17,uVar27 != 0);
          pppppppuVar19 = (ushort *******)&local_3c0;
          if (7 < local_3a8) {
            pppppppuVar19 = local_3c0;
          }
          iVar18 = 0;
          uVar7 = *(ushort *)pppppppuVar19;
          while (uVar7 != 0) {
            if ((uVar7 < 0x30) || (0x39 < *(ushort *)pppppppuVar19)) {
              uVar7 = *(ushort *)pppppppuVar19;
              if ((ushort)(uVar7 - 0x41) < 0x1a) {
                iVar18 = iVar18 * 0x3e + -0x37;
              }
              else {
                if (0x19 < (ushort)(uVar7 - 0x61)) {
                  iVar18 = 0;
                  break;
                }
                iVar18 = iVar18 * 0x3e + -0x3d;
              }
              iVar18 = iVar18 + (uint)uVar7;
            }
            else {
              iVar18 = iVar18 * 0x3e + -0x30 + (uint)*(ushort *)pppppppuVar19;
            }
            pppppppuVar19 = (ushort *******)((longlong)pppppppuVar19 + 2);
            uVar7 = *(ushort *)pppppppuVar19;
          }
          *(int *)(pppppplVar24 + 7) = iVar18 + -0x10;
          FUN_140002a40(&local_3c0);
          local_340 = (longlong *******)0x0;
          plStack_338 = (longlong *)0x0;
          local_330 = 0;
          uStack_328 = 0;
          if (local_310 == 0) goto LAB_14008bb57;
          pppppppuVar17 = &local_320;
          if (7 < uStack_308) {
            pppppppuVar17 = local_320;
          }
          FUN_140003b50(&local_340,(longlong)pppppppuVar17 + 2,local_310 != 1);
          ppppppplVar21 = (longlong *******)&local_340;
          if (7 < uStack_328) {
            ppppppplVar21 = local_340;
          }
          uVar8 = FUN_14006e9d0(ppppppplVar21);
          *(undefined4 *)((longlong)pppppplVar24 + 0x3c) = uVar8;
          FUN_140002a40(&local_340);
          local_340 = (longlong *******)0x0;
          plStack_338 = (longlong *)0x0;
          local_330 = 0;
          uStack_328 = 0;
          if (local_310 < 2) goto LAB_14008bb57;
          uVar27 = 2;
          if (local_310 - 2 < 2) {
            uVar27 = local_310 - 2;
          }
          pppppppuVar17 = &local_320;
          if (7 < uStack_308) {
            pppppppuVar17 = local_320;
          }
          FUN_140003b50(&local_340,(longlong)pppppppuVar17 + 4,uVar27);
          ppppppplVar21 = (longlong *******)&local_340;
          if (7 < uStack_328) {
            ppppppplVar21 = local_340;
          }
          uVar8 = FUN_14006e9d0(ppppppplVar21);
          *(undefined4 *)(pppppplVar24 + 8) = uVar8;
          FUN_140002a40(&local_340);
          *(uint *)(pppppplVar24 + 5) = (cVar23 == 'c') + 2;
          bVar28 = false;
          param_1 = local_4f0;
        }
        goto LAB_140089e5f;
      }
      goto switchD_140089e51_caseD_44;
    }
    uVar14 = 3;
    if (cVar25 == 'S') {
      uVar14 = 5;
    }
    if (uVar14 <= uVar27) {
      *(undefined4 *)((longlong)pppppplVar24 + 0x24) = 7;
      local_400 = (ushort *******)0x0;
      uStack_3f8 = 0;
      local_3f0 = 0;
      local_3e8 = 0;
      pppppppuVar17 = &local_320;
      if (7 < uVar26) {
        pppppppuVar17 = local_320;
      }
      FUN_140003b50(&local_400,pppppppuVar17,uVar27 != 0);
      pppppppuVar19 = (ushort *******)&local_400;
      if (7 < local_3e8) {
        pppppppuVar19 = local_400;
      }
      iVar18 = 0;
      uVar7 = *(ushort *)pppppppuVar19;
      while (uVar7 != 0) {
        if ((uVar7 < 0x30) || (0x39 < *(ushort *)pppppppuVar19)) {
          uVar7 = *(ushort *)pppppppuVar19;
          if ((ushort)(uVar7 - 0x41) < 0x1a) {
            iVar18 = iVar18 * 0x3e + -0x37;
          }
          else {
            if (0x19 < (ushort)(uVar7 - 0x61)) {
              iVar18 = 0;
              break;
            }
            iVar18 = iVar18 * 0x3e + -0x3d;
          }
          iVar18 = iVar18 + (uint)uVar7;
        }
        else {
          iVar18 = iVar18 * 0x3e + -0x30 + (uint)*(ushort *)pppppppuVar19;
        }
        pppppppuVar19 = (ushort *******)((longlong)pppppppuVar19 + 2);
        uVar7 = *(ushort *)pppppppuVar19;
      }
      *(int *)(pppppplVar24 + 7) = iVar18 + -0x10;
      FUN_140002a40(&local_400);
      local_340 = (longlong *******)0x0;
      plStack_338 = (longlong *)0x0;
      local_330 = 0;
      uStack_328 = 0;
      if (local_310 == 0) goto LAB_14008bb57;
      pppppppuVar17 = &local_320;
      if (7 < uStack_308) {
        pppppppuVar17 = local_320;
      }
      FUN_140003b50(&local_340,(longlong)pppppppuVar17 + 2,local_310 != 1);
      ppppppplVar21 = (longlong *******)&local_340;
      if (7 < uStack_328) {
        ppppppplVar21 = local_340;
      }
      uVar8 = FUN_14006e9d0(ppppppplVar21);
      *(undefined4 *)((longlong)pppppplVar24 + 0x3c) = uVar8;
      FUN_140002a40(&local_340);
      uVar27 = uStack_308;
      pppppppuVar17 = local_320;
      lVar9 = local_4f0;
      iVar18 = *(int *)(param_1 + 0x9c);
      *(int *)(pppppplVar24 + 0x12) = iVar18;
      if ((iVar18 == 1) || (iVar18 - 2U < 5)) {
        *(undefined4 *)((longlong)pppppplVar24 + 0x2c) = 2;
        pppppppuVar15 = &local_320;
        if (7 < uStack_308) {
          pppppppuVar15 = local_320;
        }
        lVar20 = 4;
        if (cVar25 == 'S') {
          lVar20 = 8;
        }
        if (*(short *)(lVar20 + (longlong)pppppppuVar15) == 0x49) {
          *(undefined4 *)(pppppplVar24 + 6) = 1;
        }
        *(undefined4 *)((longlong)pppppplVar24 + 0x94) = 5;
        *(undefined4 *)(pppppplVar24 + 10) = *(undefined4 *)(local_4f0 + 0x98);
        puVar10 = *(undefined8 **)(local_4f0 + 0x40);
        if (puVar10 == *(undefined8 **)(local_4f0 + 0x48)) {
          FUN_1400209b0(local_4f0 + 0x38,puVar10,&local_300);
          pppppplVar24 = local_300;
        }
        else {
          *puVar10 = 0;
          puVar10[1] = 0;
          if (pppppplStack_2f8 != (longlong ******)0x0) {
            LOCK();
            *(int *)(pppppplStack_2f8 + 1) = *(int *)(pppppplStack_2f8 + 1) + 1;
            UNLOCK();
          }
          *puVar10 = pppppplVar24;
          puVar10[1] = pppppplStack_2f8;
          *(longlong *)(local_4f0 + 0x40) = *(longlong *)(local_4f0 + 0x40) + 0x10;
        }
        pppppplVar3 = pppppplStack_2f8;
        *(undefined4 *)(lVar9 + 0x9c) = 7;
        pppppplVar16 = (longlong ******)FUN_1400f3188(200);
        local_340 = (longlong *******)pppppplVar16;
        if (pppppplVar16 != (longlong ******)0x0) {
          *pppppplVar16 = (longlong *****)0x0;
          pppppplVar16[1] = (longlong *****)0x0;
          *(undefined4 *)(pppppplVar16 + 1) = 1;
          *(undefined4 *)((longlong)pppppplVar16 + 0xc) = 1;
          *pppppplVar16 =
               (longlong *****)std::_Ref_count_obj2<ChuniChartUgcParser::UgcRawNote>::vftable;
          FUN_14008d440(pppppplVar16 + 2,pppppplVar24);
        }
        pppppplVar24 = pppppplVar16 + 2;
        local_300 = pppppplVar24;
        pppppplStack_2f8 = pppppplVar16;
        if (pppppplVar3 != (longlong ******)0x0) {
          LOCK();
          pppppplVar2 = pppppplVar3 + 1;
          iVar18 = *(int *)pppppplVar2;
          *(int *)pppppplVar2 = *(int *)pppppplVar2 + -1;
          UNLOCK();
          if (iVar18 == 1) {
            (*(code *)**pppppplVar3)(pppppplVar3);
            LOCK();
            piVar4 = (int *)((longlong)pppppplVar3 + 0xc);
            iVar18 = *piVar4;
            *piVar4 = *piVar4 + -1;
            UNLOCK();
            if (iVar18 == 1) {
              (*(code *)(*pppppplVar3)[1])(pppppplVar3);
            }
          }
        }
        *(uint *)((longlong)pppppplVar16 + 0x34) = (cVar25 == 'S') + 8;
        pppppplVar16[7] = (longlong *****)0x1;
        local_3e0 = (ushort *******)0x0;
        uStack_3d8 = 0;
        local_3d0 = 0;
        local_3c8 = 0;
        pppppppuVar15 = &local_320;
        if (7 < uVar27) {
          pppppppuVar15 = pppppppuVar17;
        }
        FUN_140003b50(&local_3e0,pppppppuVar15,local_310 != 0);
        pppppppuVar19 = (ushort *******)&local_3e0;
        if (7 < local_3c8) {
          pppppppuVar19 = local_3e0;
        }
        iVar18 = 0;
        uVar7 = *(ushort *)pppppppuVar19;
        while (uVar7 != 0) {
          if ((uVar7 < 0x30) || (0x39 < *(ushort *)pppppppuVar19)) {
            uVar7 = *(ushort *)pppppppuVar19;
            if ((ushort)(uVar7 - 0x41) < 0x1a) {
              iVar18 = iVar18 * 0x3e + -0x37;
            }
            else {
              if (0x19 < (ushort)(uVar7 - 0x61)) {
                iVar18 = 0;
                break;
              }
              iVar18 = iVar18 * 0x3e + -0x3d;
            }
            iVar18 = iVar18 + (uint)uVar7;
          }
          else {
            iVar18 = iVar18 * 0x3e + -0x30 + (uint)*(ushort *)pppppppuVar19;
          }
          pppppppuVar19 = (ushort *******)((longlong)pppppppuVar19 + 2);
          uVar7 = *(ushort *)pppppppuVar19;
        }
        *(int *)(pppppplVar16 + 9) = iVar18 + -0x10;
        FUN_140002a40(&local_3e0);
        local_340 = (longlong *******)0x0;
        plStack_338 = (longlong *)0x0;
        local_330 = 0;
        uStack_328 = 0;
        if (local_310 == 0) goto LAB_14008bb57;
        pppppppuVar17 = &local_320;
        if (7 < uStack_308) {
          pppppppuVar17 = local_320;
        }
        FUN_140003b50(&local_340,(longlong)pppppppuVar17 + 2,local_310 != 1);
        ppppppplVar21 = (longlong *******)&local_340;
        if (7 < uStack_328) {
          ppppppplVar21 = local_340;
        }
        uVar8 = FUN_14006e9d0(ppppppplVar21);
        *(undefined4 *)((longlong)pppppplVar16 + 0x4c) = uVar8;
        FUN_140002a40(&local_340);
        if (*(int *)((longlong)pppppplVar16 + 0x34) == 9) {
          local_340 = (longlong *******)0x0;
          plStack_338 = (longlong *)0x0;
          local_330 = 0;
          uStack_328 = 0;
          if (local_310 < 2) goto LAB_14008bb57;
          uVar27 = 2;
          if (local_310 - 2 < 2) {
            uVar27 = local_310 - 2;
          }
          pppppppuVar17 = &local_320;
          if (7 < uStack_308) {
            pppppppuVar17 = local_320;
          }
          FUN_140003b50(&local_340,(longlong)pppppppuVar17 + 4,uVar27);
          ppppppplVar21 = (longlong *******)&local_340;
          if (7 < uStack_328) {
            ppppppplVar21 = local_340;
          }
          uVar8 = FUN_14006e9d0(ppppppplVar21);
          *(undefined4 *)(pppppplVar16 + 10) = uVar8;
          FUN_140002a40(&local_340);
        }
        bVar28 = true;
        param_1 = local_4f0;
        goto LAB_140089e5f;
      }
    }
    break;
  case 'a':
    if (4 < uVar27) {
      *(undefined4 *)((longlong)pppppplVar24 + 0x24) = 7;
      local_460 = (ushort *******)0x0;
      uStack_458 = 0;
      local_450 = 0;
      local_448 = 0;
      pppppppuVar17 = &local_320;
      if (7 < uVar26) {
        pppppppuVar17 = local_320;
      }
      FUN_140003b50(&local_460,pppppppuVar17,uVar27 != 0);
      pppppppuVar19 = (ushort *******)&local_460;
      if (7 < local_448) {
        pppppppuVar19 = local_460;
      }
      iVar18 = 0;
      uVar7 = *(ushort *)pppppppuVar19;
      while (uVar7 != 0) {
        if ((uVar7 < 0x30) || (0x39 < *(ushort *)pppppppuVar19)) {
          uVar7 = *(ushort *)pppppppuVar19;
          if ((ushort)(uVar7 - 0x41) < 0x1a) {
            iVar18 = iVar18 * 0x3e + -0x37;
          }
          else {
            if (0x19 < (ushort)(uVar7 - 0x61)) {
              iVar18 = 0;
              break;
            }
            iVar18 = iVar18 * 0x3e + -0x3d;
          }
          iVar18 = iVar18 + (uint)uVar7;
        }
        else {
          iVar18 = iVar18 * 0x3e + -0x30 + (uint)*(ushort *)pppppppuVar19;
        }
        pppppppuVar19 = (ushort *******)((longlong)pppppppuVar19 + 2);
        uVar7 = *(ushort *)pppppppuVar19;
      }
      *(int *)(pppppplVar24 + 7) = iVar18 + -0x10;
      FUN_140002a40(&local_460);
      local_340 = (longlong *******)0x0;
      plStack_338 = (longlong *)0x0;
      local_330 = 0;
      uStack_328 = 0;
      if (local_310 == 0) goto LAB_14008bb57;
      pppppppuVar17 = &local_320;
      if (7 < uStack_308) {
        pppppppuVar17 = local_320;
      }
      FUN_140003b50(&local_340,(longlong)pppppppuVar17 + 2,local_310 != 1);
      ppppppplVar21 = (longlong *******)&local_340;
      if (7 < uStack_328) {
        ppppppplVar21 = local_340;
      }
      uVar8 = FUN_14006e9d0(ppppppplVar21);
      *(undefined4 *)((longlong)pppppplVar24 + 0x3c) = uVar8;
      FUN_140002a40(&local_340);
      iVar18 = *(int *)(param_1 + 0x9c);
      *(int *)(pppppplVar24 + 0x12) = iVar18;
      if ((iVar18 == 1) || (iVar18 - 2U < 5)) {
        local_2f0 = (undefined8 *******)0x0;
        uStack_2e8 = 0;
        local_2e0 = 0;
        local_2d8 = 0;
        if (local_310 < 2) goto LAB_14008bb57;
        uVar27 = 2;
        if (local_310 - 2 < 2) {
          uVar27 = local_310 - 2;
        }
        pppppppuVar17 = &local_320;
        if (7 < uStack_308) {
          pppppppuVar17 = local_320;
        }
        FUN_140003b50(&local_2f0,(longlong)pppppppuVar17 + 4,uVar27);
        pppppppuVar17 = &local_2f0;
        if (7 < local_2d8) {
          pppppppuVar17 = local_2f0;
        }
        if (local_2e0 == 2) {
          psVar22 = &DAT_14038ac5c;
          lVar9 = 2;
          do {
            if (*(short *)((longlong)psVar22 + (longlong)pppppppuVar17 + -0x14038ac5c) != *psVar22)
            goto LAB_14008a6d2;
            psVar22 = psVar22 + 1;
            lVar9 = lVar9 + -1;
          } while (lVar9 != 0);
          *(undefined4 *)((longlong)pppppplVar24 + 0x2c) = 3;
        }
        else {
LAB_14008a6d2:
          pppppppuVar17 = &local_2f0;
          if (7 < local_2d8) {
            pppppppuVar17 = local_2f0;
          }
          if (local_2e0 == 2) {
            psVar22 = &DAT_1403513f8;
            lVar9 = 2;
            do {
              if (*(short *)((longlong)(pppppppuVar17 + -0x2806a27f) + (longlong)psVar22) !=
                  *psVar22) goto LAB_14008a71e;
              psVar22 = psVar22 + 1;
              lVar9 = lVar9 + -1;
            } while (lVar9 != 0);
            *(undefined4 *)((longlong)pppppplVar24 + 0x2c) = 7;
          }
          else {
LAB_14008a71e:
            pppppppuVar17 = &local_2f0;
            if (7 < local_2d8) {
              pppppppuVar17 = local_2f0;
            }
            if (local_2e0 == 2) {
              psVar22 = &DAT_140351400;
              lVar9 = 2;
              do {
                if (*(short *)((longlong)(pppppppuVar17 + -0x2806a280) + (longlong)psVar22) !=
                    *psVar22) goto LAB_14008a762;
                psVar22 = psVar22 + 1;
                lVar9 = lVar9 + -1;
              } while (lVar9 != 0);
              *(undefined4 *)((longlong)pppppplVar24 + 0x2c) = 8;
            }
            else {
LAB_14008a762:
              pppppppuVar17 = &local_2f0;
              if (7 < local_2d8) {
                pppppppuVar17 = local_2f0;
              }
              if (local_2e0 == 2) {
                psVar22 = &DAT_140351408;
                lVar9 = 2;
                do {
                  if (*(short *)((longlong)psVar22 + (longlong)(pppppppuVar17 + -0x2806a281)) !=
                      *psVar22) goto LAB_14008a7ab;
                  psVar22 = psVar22 + 1;
                  lVar9 = lVar9 + -1;
                } while (lVar9 != 0);
                *(undefined4 *)((longlong)pppppplVar24 + 0x2c) = 9;
              }
              else {
LAB_14008a7ab:
                pppppppuVar17 = &local_2f0;
                if (7 < local_2d8) {
                  pppppppuVar17 = local_2f0;
                }
                if (local_2e0 == 2) {
                  psVar22 = &DAT_140351410;
                  lVar9 = 2;
                  do {
                    if (*(short *)((longlong)psVar22 + (longlong)(pppppppuVar17 + -0x2806a282)) !=
                        *psVar22) goto LAB_14008a7eb;
                    psVar22 = psVar22 + 1;
                    lVar9 = lVar9 + -1;
                  } while (lVar9 != 0);
                  *(undefined4 *)((longlong)pppppplVar24 + 0x2c) = 10;
                }
                else {
LAB_14008a7eb:
                  *(undefined4 *)((longlong)pppppplVar24 + 0x2c) = 2;
                }
              }
            }
          }
        }
        FUN_140002a40(&local_2f0);
        pppppppuVar17 = &local_320;
        if (7 < uStack_308) {
          pppppppuVar17 = local_320;
        }
        param_1 = local_4f0;
        if (*(short *)(pppppppuVar17 + 1) != 0x49) goto LAB_14008a3ce;
        *(undefined4 *)(pppppplVar24 + 6) = 1;
        bVar28 = false;
        goto LAB_140089e5f;
      }
    }
    break;
  case 'c':
    *(undefined4 *)((longlong)pppppplVar24 + 0x24) = 0xb;
    goto switchD_140089e51_caseD_44;
  case 'd':
    if (uVar27 < 2) break;
    *(undefined4 *)((longlong)pppppplVar24 + 0x24) = 4;
    local_480 = (ushort *******)0x0;
    uStack_478 = 0;
    local_470 = 0;
    local_468 = 0;
    pppppppuVar17 = &local_320;
    if (7 < uVar26) {
      pppppppuVar17 = local_320;
    }
    FUN_140003b50(&local_480,pppppppuVar17,uVar27 != 0);
    pppppppuVar19 = (ushort *******)&local_480;
    if (7 < local_468) {
      pppppppuVar19 = local_480;
    }
    iVar18 = 0;
    uVar7 = *(ushort *)pppppppuVar19;
    if (uVar7 == 0) {
LAB_14008a49c:
      iVar18 = -0x10;
      pppppppuVar19 = (ushort *******)&local_480;
    }
    else {
      do {
        if ((uVar7 < 0x30) || (0x39 < *(ushort *)pppppppuVar19)) {
          uVar7 = *(ushort *)pppppppuVar19;
          if ((ushort)(uVar7 - 0x41) < 0x1a) {
            iVar18 = iVar18 * 0x3e + -0x37;
          }
          else {
            if (0x19 < (ushort)(uVar7 - 0x61)) goto LAB_14008a49c;
            iVar18 = iVar18 * 0x3e + -0x3d;
          }
          iVar18 = iVar18 + (uint)uVar7;
        }
        else {
          iVar18 = iVar18 * 0x3e + -0x30 + (uint)*(ushort *)pppppppuVar19;
        }
        pppppppuVar19 = (ushort *******)((longlong)pppppppuVar19 + 2);
        uVar7 = *(ushort *)pppppppuVar19;
      } while (uVar7 != 0);
      iVar18 = iVar18 + -0x10;
      pppppppuVar19 = (ushort *******)&local_480;
    }
LAB_140089f32:
    *(int *)(pppppplVar24 + 7) = iVar18;
    FUN_140002a40(pppppppuVar19);
    local_340 = (longlong *******)0x0;
    plStack_338 = (longlong *)0x0;
    local_330 = 0;
    uStack_328 = 0;
    if (local_310 == 0) {
LAB_14008bb57:
                    /* WARNING: Subroutine does not return */
      FUN_140008620();
    }
    pppppppuVar17 = &local_320;
    if (7 < uStack_308) {
      pppppppuVar17 = local_320;
    }
    FUN_140003b50(&local_340,(longlong)pppppppuVar17 + 2,local_310 != 1);
    ppppppplVar21 = (longlong *******)&local_340;
    if (7 < uStack_328) {
      ppppppplVar21 = local_340;
    }
    uVar8 = FUN_14006e9d0(ppppppplVar21);
    *(undefined4 *)((longlong)pppppplVar24 + 0x3c) = uVar8;
    FUN_140002a40(&local_340);
    bVar28 = false;
    param_1 = param_1;
    goto LAB_140089e5f;
  case 'f':
    if (2 < uVar27) {
      *(undefined4 *)((longlong)pppppplVar24 + 0x24) = 3;
      local_4a0 = (ushort *******)0x0;
      uStack_498 = 0;
      local_490 = 0;
      local_488 = 0;
      pppppppuVar17 = &local_320;
      if (7 < uVar26) {
        pppppppuVar17 = local_320;
      }
      FUN_140003b50(&local_4a0,pppppppuVar17,uVar27 != 0);
      pppppppuVar19 = (ushort *******)&local_4a0;
      if (7 < local_488) {
        pppppppuVar19 = local_4a0;
      }
      iVar18 = 0;
      uVar7 = *(ushort *)pppppppuVar19;
      while (uVar7 != 0) {
        if ((uVar7 < 0x30) || (0x39 < *(ushort *)pppppppuVar19)) {
          uVar7 = *(ushort *)pppppppuVar19;
          if ((ushort)(uVar7 - 0x41) < 0x1a) {
            iVar18 = iVar18 * 0x3e + -0x37;
          }
          else {
            if (0x19 < (ushort)(uVar7 - 0x61)) {
              iVar18 = 0;
              break;
            }
            iVar18 = iVar18 * 0x3e + -0x3d;
          }
          iVar18 = iVar18 + (uint)uVar7;
        }
        else {
          iVar18 = iVar18 * 0x3e + -0x30 + (uint)*(ushort *)pppppppuVar19;
        }
        pppppppuVar19 = (ushort *******)((longlong)pppppppuVar19 + 2);
        uVar7 = *(ushort *)pppppppuVar19;
      }
      *(int *)(pppppplVar24 + 7) = iVar18 + -0x10;
      FUN_140002a40(&local_4a0);
      local_340 = (longlong *******)0x0;
      plStack_338 = (longlong *)0x0;
      local_330 = 0;
      uStack_328 = 0;
      if (local_310 == 0) goto LAB_14008bb57;
      pppppppuVar17 = &local_320;
      if (7 < uStack_308) {
        pppppppuVar17 = local_320;
      }
      FUN_140003b50(&local_340,(longlong)pppppppuVar17 + 2,local_310 != 1);
      ppppppplVar21 = (longlong *******)&local_340;
      if (7 < uStack_328) {
        ppppppplVar21 = local_340;
      }
      uVar8 = FUN_14006e9d0(ppppppplVar21);
      *(undefined4 *)((longlong)pppppplVar24 + 0x3c) = uVar8;
      FUN_140002a40(&local_340);
      pppppppuVar17 = &local_320;
      if (7 < uStack_308) {
        pppppppuVar17 = local_320;
      }
      if (*(short *)((longlong)pppppppuVar17 + 4) == 0x4c) {
        *(undefined4 *)((longlong)pppppplVar24 + 0x2c) = 5;
LAB_14008a3ce:
        bVar28 = false;
      }
      else {
        uVar8 = 6;
        if (*(short *)((longlong)pppppppuVar17 + 4) != 0x52) {
          uVar8 = 1;
        }
        *(undefined4 *)((longlong)pppppplVar24 + 0x2c) = uVar8;
        bVar28 = false;
        param_1 = param_1;
      }
      goto LAB_140089e5f;
    }
    break;
  case 'h':
  case 's':
    if (local_4f8 != '\0') {
      if (cVar6 != '\0') {
        iVar18 = *(int *)(*(longlong *)(param_1 + 0xb0) + 0x24);
        if (iVar18 == 5) {
          *(undefined4 *)((longlong)pppppplVar24 + 0x24) = 5;
          *(undefined4 *)(pppppplVar24 + 5) = 2;
          *(undefined4 *)(pppppplVar24 + 7) =
               *(undefined4 *)(*(longlong *)(local_4f0 + 0xb0) + 0x38);
          *(undefined4 *)((longlong)pppppplVar24 + 0x3c) =
               *(undefined4 *)(*(longlong *)(local_4f0 + 0xb0) + 0x3c);
          param_1 = local_4f0;
        }
        else if (iVar18 == 6) {
          if (1 < uVar27) {
            *(undefined4 *)((longlong)pppppplVar24 + 0x24) = 6;
            local_420 = (ushort *******)0x0;
            uStack_418 = 0;
            local_410 = 0;
            local_408 = 0;
            pppppppuVar17 = &local_320;
            if (7 < uVar26) {
              pppppppuVar17 = local_320;
            }
            FUN_140003b50(&local_420,pppppppuVar17,uVar27 != 0);
            pppppppuVar19 = (ushort *******)&local_420;
            if (7 < local_408) {
              pppppppuVar19 = local_420;
            }
            iVar18 = 0;
            uVar7 = *(ushort *)pppppppuVar19;
            while (uVar7 != 0) {
              if ((uVar7 < 0x30) || (0x39 < *(ushort *)pppppppuVar19)) {
                uVar7 = *(ushort *)pppppppuVar19;
                if ((ushort)(uVar7 - 0x41) < 0x1a) {
                  iVar18 = iVar18 * 0x3e + -0x37;
                }
                else {
                  if (0x19 < (ushort)(uVar7 - 0x61)) {
                    iVar18 = 0;
                    break;
                  }
                  iVar18 = iVar18 * 0x3e + -0x3d;
                }
                iVar18 = iVar18 + (uint)uVar7;
              }
              else {
                iVar18 = iVar18 * 0x3e + -0x30 + (uint)*(ushort *)pppppppuVar19;
              }
              pppppppuVar19 = (ushort *******)((longlong)pppppppuVar19 + 2);
              uVar7 = *(ushort *)pppppppuVar19;
            }
            *(int *)(pppppplVar24 + 7) = iVar18 + -0x10;
            FUN_140002a40(&local_420);
            local_340 = (longlong *******)0x0;
            plStack_338 = (longlong *)0x0;
            local_330 = 0;
            uStack_328 = 0;
            if (local_310 == 0) goto LAB_14008bb57;
            pppppppuVar17 = &local_320;
            if (7 < uStack_308) {
              pppppppuVar17 = local_320;
            }
            FUN_140003b50(&local_340,(longlong)pppppppuVar17 + 2,local_310 != 1);
            ppppppplVar21 = (longlong *******)&local_340;
            if (7 < uStack_328) {
              ppppppplVar21 = local_340;
            }
            uVar8 = FUN_14006e9d0(ppppppplVar21);
            *(undefined4 *)((longlong)pppppplVar24 + 0x3c) = uVar8;
            FUN_140002a40(&local_340);
            if (cVar23 == 'c') {
              *(undefined4 *)(pppppplVar24 + 5) = 3;
              bVar28 = false;
              param_1 = param_1;
            }
            else {
              uVar8 = 4;
              if (cVar23 != 'v') {
                uVar8 = 2;
              }
              *(undefined4 *)(pppppplVar24 + 5) = uVar8;
              bVar28 = false;
              param_1 = local_4f0;
            }
            goto LAB_140089e5f;
          }
          break;
        }
      }
      goto switchD_140089e51_caseD_44;
    }
    if ((ulonglong)(cVar25 == 's') + 2 <= uVar27) {
      *(uint *)((longlong)pppppplVar24 + 0x24) = (cVar25 == 's') + 5;
      *(undefined4 *)(pppppplVar24 + 5) = 1;
      local_440 = (ushort *******)0x0;
      uStack_438 = 0;
      local_430 = 0;
      local_428 = 0;
      pppppppuVar17 = &local_320;
      if (7 < uVar26) {
        pppppppuVar17 = local_320;
      }
      FUN_140003b50(&local_440,pppppppuVar17,uVar27 != 0);
      pppppppuVar19 = (ushort *******)&local_440;
      if (7 < local_428) {
        pppppppuVar19 = local_440;
      }
      iVar18 = 0;
      uVar7 = *(ushort *)pppppppuVar19;
      while (uVar7 != 0) {
        if ((uVar7 < 0x30) || (0x39 < *(ushort *)pppppppuVar19)) {
          uVar7 = *(ushort *)pppppppuVar19;
          if ((ushort)(uVar7 - 0x41) < 0x1a) {
            iVar18 = iVar18 * 0x3e + -0x37;
          }
          else {
            if (0x19 < (ushort)(uVar7 - 0x61)) {
              iVar18 = 0;
              break;
            }
            iVar18 = iVar18 * 0x3e + -0x3d;
          }
          iVar18 = iVar18 + (uint)uVar7;
        }
        else {
          iVar18 = iVar18 * 0x3e + -0x30 + (uint)*(ushort *)pppppppuVar19;
        }
        pppppppuVar19 = (ushort *******)((longlong)pppppppuVar19 + 2);
        uVar7 = *(ushort *)pppppppuVar19;
      }
      *(int *)(pppppplVar24 + 7) = iVar18 + -0x10;
      FUN_140002a40(&local_440);
      local_340 = (longlong *******)0x0;
      plStack_338 = (longlong *)0x0;
      local_330 = 0;
      uStack_328 = 0;
      if (local_310 == 0) goto LAB_14008bb57;
      pppppppuVar17 = &local_320;
      if (7 < uStack_308) {
        pppppppuVar17 = local_320;
      }
      FUN_140003b50(&local_340,(longlong)pppppppuVar17 + 2,local_310 != 1);
      ppppppplVar21 = (longlong *******)&local_340;
      if (7 < uStack_328) {
        ppppppplVar21 = local_340;
      }
      uVar8 = FUN_14006e9d0(ppppppplVar21);
      *(undefined4 *)((longlong)pppppplVar24 + 0x3c) = uVar8;
      FUN_140002a40(&local_340);
      if (cVar25 == 's') {
        local_340 = (longlong *******)0x0;
        plStack_338 = (longlong *)0x0;
        local_330 = 0;
        uStack_328 = 0;
        if (local_310 < 2) goto LAB_14008bb57;
        pppppppuVar17 = &local_320;
        if (7 < uStack_308) {
          pppppppuVar17 = local_320;
        }
        FUN_140003b50(&local_340,(longlong)pppppppuVar17 + 4,local_310 != 2);
        ppppppplVar21 = (longlong *******)&local_340;
        if (7 < uStack_328) {
          ppppppplVar21 = local_340;
        }
        uVar8 = FUN_14006e9d0(ppppppplVar21);
        uVar8 = FUN_14004b0f0(uVar8);
        *(undefined4 *)((longlong)pppppplVar24 + 0x34) = uVar8;
        FUN_140002a40(&local_340);
        if ((*(int *)((longlong)pppppplVar24 + 0x34) != 0) &&
           (*(int *)((longlong)pppppplVar24 + 0x34) != 0x23)) {
          *(undefined4 *)((longlong)pppppplVar24 + 0x34) = 0;
          bVar28 = true;
          param_1 = param_1;
          goto LAB_140089e5f;
        }
      }
      bVar28 = true;
      param_1 = param_1;
      goto LAB_140089e5f;
    }
    break;
  case 't':
    if (1 < uVar27) {
      *(undefined4 *)((longlong)pppppplVar24 + 0x24) = 1;
      local_4e0 = (ushort *******)0x0;
      uStack_4d8 = 0;
      local_4d0 = 0;
      local_4c8 = 0;
      pppppppuVar17 = &local_320;
      if (7 < uVar26) {
        pppppppuVar17 = local_320;
      }
      FUN_140003b50(&local_4e0,pppppppuVar17,uVar27 != 0);
      pppppppuVar19 = (ushort *******)&local_4e0;
      if (7 < local_4c8) {
        pppppppuVar19 = local_4e0;
      }
      iVar18 = 0;
      uVar7 = *(ushort *)pppppppuVar19;
      while (uVar7 != 0) {
        if ((uVar7 < 0x30) || (0x39 < *(ushort *)pppppppuVar19)) {
          uVar7 = *(ushort *)pppppppuVar19;
          if ((ushort)(uVar7 - 0x41) < 0x1a) {
            iVar18 = iVar18 * 0x3e + -0x37;
          }
          else {
            if (0x19 < (ushort)(uVar7 - 0x61)) {
              iVar18 = 0;
              break;
            }
            iVar18 = iVar18 * 0x3e + -0x3d;
          }
          iVar18 = iVar18 + (uint)uVar7;
        }
        else {
          iVar18 = iVar18 * 0x3e + -0x30 + (uint)*(ushort *)pppppppuVar19;
        }
        pppppppuVar19 = (ushort *******)((longlong)pppppppuVar19 + 2);
        uVar7 = *(ushort *)pppppppuVar19;
      }
      iVar18 = iVar18 + -0x10;
      pppppppuVar19 = (ushort *******)&local_4e0;
      goto LAB_140089f32;
    }
    break;
  case 'x':
    if (2 < uVar27) {
      *(undefined4 *)((longlong)pppppplVar24 + 0x24) = 2;
      local_4c0 = (ushort *******)0x0;
      uStack_4b8 = 0;
      local_4b0 = 0;
      local_4a8 = 0;
      pppppppuVar17 = &local_320;
      if (7 < uVar26) {
        pppppppuVar17 = local_320;
      }
      FUN_140003b50(&local_4c0,pppppppuVar17,uVar27 != 0);
      pppppppuVar19 = (ushort *******)&local_4c0;
      if (7 < local_4a8) {
        pppppppuVar19 = local_4c0;
      }
      iVar18 = 0;
      uVar7 = *(ushort *)pppppppuVar19;
      while (uVar7 != 0) {
        if ((uVar7 < 0x30) || (0x39 < *(ushort *)pppppppuVar19)) {
          uVar7 = *(ushort *)pppppppuVar19;
          if ((ushort)(uVar7 - 0x41) < 0x1a) {
            iVar18 = iVar18 * 0x3e + -0x37;
          }
          else {
            if (0x19 < (ushort)(uVar7 - 0x61)) {
              iVar18 = 0;
              break;
            }
            iVar18 = iVar18 * 0x3e + -0x3d;
          }
          iVar18 = iVar18 + (uint)uVar7;
        }
        else {
          iVar18 = iVar18 * 0x3e + -0x30 + (uint)*(ushort *)pppppppuVar19;
        }
        pppppppuVar19 = (ushort *******)((longlong)pppppppuVar19 + 2);
        uVar7 = *(ushort *)pppppppuVar19;
      }
      *(int *)(pppppplVar24 + 7) = iVar18 + -0x10;
      FUN_140002a40(&local_4c0);
      local_340 = (longlong *******)0x0;
      plStack_338 = (longlong *)0x0;
      local_330 = 0;
      uStack_328 = 0;
      if (local_310 == 0) goto LAB_14008bb57;
      pppppppuVar17 = &local_320;
      if (7 < uStack_308) {
        pppppppuVar17 = local_320;
      }
      FUN_140003b50(&local_340,(longlong)pppppppuVar17 + 2,local_310 != 1);
      ppppppplVar21 = (longlong *******)&local_340;
      if (7 < uStack_328) {
        ppppppplVar21 = local_340;
      }
      uVar8 = FUN_14006e9d0(ppppppplVar21);
      *(undefined4 *)((longlong)pppppplVar24 + 0x3c) = uVar8;
      FUN_140002a40(&local_340);
      pppppppuVar17 = &local_320;
      if (7 < uStack_308) {
        pppppppuVar17 = local_320;
      }
      param_1 = local_4f0;
      switch(*(undefined2 *)((longlong)pppppppuVar17 + 4)) {
      case 0x41:
        *(undefined4 *)((longlong)pppppplVar24 + 0x2c) = 0xb;
        bVar28 = false;
        break;
      default:
        *(undefined4 *)((longlong)pppppplVar24 + 0x2c) = 2;
        bVar28 = false;
        break;
      case 0x43:
        *(undefined4 *)((longlong)pppppplVar24 + 0x2c) = 4;
        bVar28 = false;
        break;
      case 0x44:
        *(undefined4 *)((longlong)pppppplVar24 + 0x2c) = 3;
        bVar28 = false;
        break;
      case 0x49:
        *(undefined4 *)((longlong)pppppplVar24 + 0x2c) = 0xd;
        bVar28 = false;
        break;
      case 0x4c:
        *(undefined4 *)((longlong)pppppplVar24 + 0x2c) = 5;
        bVar28 = false;
        break;
      case 0x4f:
        *(undefined4 *)((longlong)pppppplVar24 + 0x2c) = 0xe;
        bVar28 = false;
        break;
      case 0x52:
        *(undefined4 *)((longlong)pppppplVar24 + 0x2c) = 6;
        bVar28 = false;
        break;
      case 0x57:
        *(undefined4 *)((longlong)pppppplVar24 + 0x2c) = 0xc;
        bVar28 = false;
      }
      goto LAB_140089e5f;
    }
  }
  goto LAB_140089e6a;
switchD_140089e51_caseD_44:
  bVar28 = false;
LAB_140089e5f:
  iVar18 = *(int *)((longlong)pppppplVar24 + 0x24);
  if (iVar18 != 0) {
    if (iVar18 == 6) {
      iVar18 = *(int *)(pppppplVar24 + 5);
joined_r0x00014008b99d:
      if (iVar18 == 5) goto LAB_14008b99f;
    }
    else {
      if (iVar18 == 5) {
        if (*(int *)(pppppplVar24 + 5) != 5) goto LAB_14008b9a9;
      }
      else if (iVar18 == 8) {
        iVar18 = *(int *)(pppppplVar24 + 5);
        if (iVar18 != 5) {
joined_r0x00014008b990:
          if (iVar18 != 6) goto LAB_14008b9a9;
        }
      }
      else {
        if (iVar18 != 9) {
          if (iVar18 == 10) {
            iVar18 = *(int *)(pppppplVar24 + 5);
            goto joined_r0x00014008b99d;
          }
          goto LAB_14008b9a9;
        }
        if (*(int *)(pppppplVar24 + 5) != 5) {
          iVar18 = *(int *)(pppppplVar24 + 5);
          goto joined_r0x00014008b990;
        }
      }
LAB_14008b99f:
      *(undefined4 *)((longlong)pppppplVar24 + 0x94) = 10;
    }
LAB_14008b9a9:
    if (*(int *)((longlong)pppppplVar24 + 0x24) == 7) {
      *(undefined4 *)((longlong)pppppplVar24 + 0x94) = 5;
    }
    *(undefined4 *)(pppppplVar24 + 10) = *(undefined4 *)(param_1 + 0x98);
    *(undefined4 *)(param_1 + 0x9c) = *(undefined4 *)((longlong)pppppplVar24 + 0x24);
    if (local_4f8 == '\0') {
      if (bVar28) {
        *(int *)(pppppplVar24 + 0x13) =
             (int)(*(longlong *)(param_1 + 0x40) - *(longlong *)(param_1 + 0x38) >> 4);
        if (pppppplStack_2f8 != (longlong ******)0x0) {
          LOCK();
          *(int *)(pppppplStack_2f8 + 1) = *(int *)(pppppplStack_2f8 + 1) + 1;
          UNLOCK();
        }
        *(longlong *******)(param_1 + 0xb0) = pppppplVar24;
        plVar5 = *(longlong **)(param_1 + 0xb8);
        *(longlong *******)(param_1 + 0xb8) = pppppplStack_2f8;
        if (plVar5 != (longlong *)0x0) {
          LOCK();
          plVar1 = plVar5 + 1;
          lVar9 = *plVar1;
          *(int *)plVar1 = (int)*plVar1 + -1;
          UNLOCK();
          if ((int)lVar9 == 1) {
            (**(code **)*plVar5)(plVar5);
            LOCK();
            piVar4 = (int *)((longlong)plVar5 + 0xc);
            iVar18 = *piVar4;
            *piVar4 = *piVar4 + -1;
            UNLOCK();
            if (iVar18 == 1) {
              (**(code **)(*plVar5 + 8))(plVar5);
            }
          }
        }
        *(undefined1 *)(param_1 + 200) = 1;
      }
    }
    else {
      pppppplVar24[0x11] = *(longlong ******)(*(longlong *)(param_1 + 0xb0) + 0x88);
      *(int *)((longlong)pppppplVar24 + 0x8c) = *(int *)((longlong)pppppplVar24 + 0x8c) + local_4e8;
      *(longlong ******)(param_1 + 0xc0) = pppppplVar24[0x11];
      *(undefined4 *)(pppppplVar24 + 0x13) = *(undefined4 *)(*(longlong *)(param_1 + 0xb0) + 0x98);
    }
    puVar10 = *(undefined8 **)(param_1 + 0x40);
    if (puVar10 == *(undefined8 **)(param_1 + 0x48)) {
      FUN_1400209b0(param_1 + 0x38,puVar10,&local_300);
    }
    else {
      *puVar10 = 0;
      puVar10[1] = 0;
      if (pppppplStack_2f8 != (longlong ******)0x0) {
        LOCK();
        *(int *)(pppppplStack_2f8 + 1) = *(int *)(pppppplStack_2f8 + 1) + 1;
        UNLOCK();
      }
      *puVar10 = pppppplVar24;
      puVar10[1] = pppppplStack_2f8;
      *(longlong *)(param_1 + 0x40) = *(longlong *)(param_1 + 0x40) + 0x10;
    }
    lVar9 = 1;
    goto LAB_14008bada;
  }
LAB_140089e6a:
  lVar9 = 0;
LAB_14008bada:
  pppppplVar24 = pppppplStack_2f8;
  if (pppppplStack_2f8 != (longlong ******)0x0) {
    LOCK();
    pppppplVar3 = pppppplStack_2f8 + 1;
    iVar18 = *(int *)pppppplVar3;
    *(int *)pppppplVar3 = *(int *)pppppplVar3 + -1;
    UNLOCK();
    if (iVar18 == 1) {
      (*(code *)**pppppplStack_2f8)(pppppplStack_2f8);
      LOCK();
      piVar4 = (int *)((longlong)pppppplVar24 + 0xc);
      iVar18 = *piVar4;
      *piVar4 = *piVar4 + -1;
      UNLOCK();
      if (iVar18 == 1) {
        (*(code *)(*pppppplVar24)[1])(pppppplVar24);
      }
    }
  }
  FUN_140002a40(&local_320);
  return lVar9;
}


=== HISPEED @ FUN_14006bfb0 14006bfb0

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


=== MRUFiles @ FUN_1400bf290 1400bf290

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400bf290(longlong param_1)

{
  int *piVar1;
  wchar_t *pwVar2;
  wchar_t *pwVar3;
  undefined8 *puVar4;
  undefined4 uVar5;
  int iVar6;
  longlong *plVar7;
  ulong *puVar8;
  size_t sVar9;
  size_t sVar10;
  longlong lVar11;
  ulonglong uVar12;
  ulonglong uVar13;
  ulonglong uVar14;
  undefined8 *puVar15;
  int iVar16;
  longlong lVar17;
  longlong lVar18;
  undefined1 auStack_d8 [32];
  undefined8 *local_b8;
  longlong local_a8;
  ulonglong *local_a0;
  ulonglong local_98;
  ulonglong uStack_90;
  longlong local_88;
  wchar_t *local_80;
  undefined8 local_78;
  undefined8 *local_70;
  undefined8 *puStack_68;
  undefined8 *local_60;
  ulonglong local_58;
  ulonglong uStack_50;
  ulonglong *local_48;
  undefined8 local_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_d8;
  uVar14 = 0;
  uVar5 = FUN_140169258(param_1,L"Settings",L"ConfVersion",0);
  *(undefined4 *)(param_1 + 0x1e8) = uVar5;
  iVar6 = FUN_140169258(param_1,L"Settings",L"LockToolbars",0);
  *(bool *)(param_1 + 0x1dd) = iVar6 != 0;
  uVar5 = FUN_140169258(param_1,L"Settings",L"PlaybackRate",0);
  *(undefined4 *)(param_1 + 0x1e0) = uVar5;
  uVar5 = FUN_140169258(param_1,L"Settings",L"MRUFiles",10);
  *(undefined4 *)(param_1 + 0x1ec) = uVar5;
  iVar6 = FUN_140169258(param_1,L"Settings",L"PrettyUgc",0);
  *(bool *)(param_1 + 0x1f0) = iVar6 != 0;
  iVar6 = FUN_140169258(param_1,L"Settings",L"EnableAntialias",1);
  *(bool *)(param_1 + 0x1f1) = iVar6 != 0;
  iVar6 = FUN_140169258(param_1,L"Settings",L"GhostNote",0);
  *(bool *)(param_1 + 0x202) = iVar6 != 0;
  iVar6 = FUN_140169258(param_1,L"Settings",L"ForceFixedJudgment",1);
  *(bool *)(param_1 + 0x203) = iVar6 != 0;
  uVar5 = FUN_140169258(param_1,L"Settings",L"ConvertNextChart",0);
  *(undefined4 *)(param_1 + 0x204) = uVar5;
  local_b8 = (undefined8 *)&DAT_14034796c;
  plVar7 = (longlong *)FUN_140169348(param_1,&local_a8,L"Settings",L"DefaultNotesDesigner");
  lVar17 = -1;
  do {
    lVar17 = lVar17 + 1;
  } while (*(short *)(*plVar7 + lVar17 * 2) != 0);
  FUN_14000cf80(param_1 + 0x208);
  LOCK();
  piVar1 = (int *)(local_a8 + -8);
  iVar6 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar6 < 2) {
    (**(code **)(**(longlong **)(local_a8 + -0x18) + 8))();
  }
  local_b8 = (undefined8 *)&DAT_14034796c;
  plVar7 = (longlong *)FUN_140169348(param_1,&local_a8,L"Settings",L"UmiguriAppDir");
  lVar17 = -1;
  do {
    lVar17 = lVar17 + 1;
  } while (*(short *)(*plVar7 + lVar17 * 2) != 0);
  local_58 = 0;
  uStack_50 = 0;
  local_48 = (ulonglong *)0x0;
  local_40 = 0;
  FUN_140003b50(&local_58);
  FUN_140003010(param_1 + 0x228,&local_58);
  FUN_140002a40(&local_58);
  LOCK();
  piVar1 = (int *)(local_a8 + -8);
  iVar6 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar6 < 2) {
    (**(code **)(**(longlong **)(local_a8 + -0x18) + 8))();
  }
  uVar5 = FUN_140169258(param_1,L"Settings",L"PlayVolumeBGM",10);
  *(undefined4 *)(param_1 + 500) = uVar5;
  uVar5 = FUN_140169258(param_1,L"Settings",L"PlayVolumeNote",10);
  *(undefined4 *)(param_1 + 0x1f8) = uVar5;
  uVar5 = FUN_140169258(param_1,L"Settings",L"PlayVolumeMet",10);
  *(undefined4 *)(param_1 + 0x1fc) = uVar5;
  iVar6 = FUN_140169258(param_1,L"Settings",L"PlayHighPerformance",1);
  *(bool *)(param_1 + 0x200) = iVar6 != 0;
  iVar6 = FUN_140169258(param_1,L"Settings",L"PlayHighResTimer",0);
  *(bool *)(param_1 + 0x201) = iVar6 != 0;
  local_80 = (wchar_t *)0x0;
  local_78 = (ulonglong)local_78._4_4_ << 0x20;
  local_b8 = &local_78;
  FUN_140169118(param_1,L"Settings",L"LastProofreadItems",&local_80);
  plVar7 = (longlong *)(param_1 + 0x2b8);
  uVar13 = local_78 & 0xffffffff;
  lVar18 = *(longlong *)(param_1 + 0x2c0);
  lVar17 = *plVar7;
  uVar12 = lVar18 - lVar17;
  if (uVar13 < uVar12) {
    lVar17 = lVar17 + uVar13;
LAB_1400bf62c:
    *(longlong *)(param_1 + 0x2c0) = lVar17;
  }
  else if (uVar12 < uVar13) {
    if (uVar13 <= (ulonglong)(*(longlong *)(param_1 + 0x2c8) - lVar17)) {
      FUN_1402d2e00(lVar18,0,uVar13 - uVar12);
      lVar17 = lVar18 + (uVar13 - uVar12);
      goto LAB_1400bf62c;
    }
    FUN_1400c2430(plVar7,uVar13);
  }
  lVar17 = *plVar7;
  if ((*(longlong *)(param_1 + 0x2c0) - lVar17 == (local_78 & 0xffffffff)) &&
     ((local_78 & 0xffffffff) != 0)) {
    if (lVar17 != 0) {
      if (local_80 != (wchar_t *)0x0) {
        FUN_1402d2760(lVar17,local_80,local_78 & 0xffffffff);
        goto LAB_1400bf674;
      }
      FUN_1402d2e00();
    }
    puVar8 = __doserrno();
    *puVar8 = 0x16;
    FUN_1402a2d14();
  }
LAB_1400bf674:
  FUN_1402ad344(local_80);
  uVar5 = FUN_140169258(param_1,L"Settings",L"LastProofreadTemplateIndex",0);
  *(undefined4 *)(param_1 + 0x2d0) = uVar5;
  local_70 = (undefined8 *)0x0;
  puStack_68 = (undefined8 *)0x0;
  local_60 = (undefined8 *)0x0;
  local_80 = (wchar_t *)0x0;
  local_b8 = (undefined8 *)&DAT_14034796c;
  FUN_140169348(param_1,&local_80,L"Settings",L"Plugins");
  pwVar3 = local_80;
  local_78 = 0;
  pwVar2 = local_80 + *(int *)(local_80 + -8);
  if (local_80 < pwVar2) {
    sVar9 = wcsspn(local_80,L";");
    if (pwVar3 + (int)sVar9 < pwVar2) {
      sVar10 = wcscspn(pwVar3 + (int)sVar9,L";");
      iVar6 = (int)sVar10 + 1 + (int)sVar9;
      FUN_14009d190(&local_80,&local_78,sVar9 & 0xffffffff,sVar10 & 0xffffffff);
      goto LAB_1400bf776;
    }
  }
  iVar6 = -1;
  if ((*(longlong **)(local_80 + -0xc) == (longlong *)0x0) ||
     (plVar7 = (longlong *)(**(code **)(**(longlong **)(local_80 + -0xc) + 0x20))(),
     plVar7 == (longlong *)0x0)) {
    plVar7 = (longlong *)FUN_140101490();
    plVar7 = (longlong *)(**(code **)(*plVar7 + 0x20))(plVar7);
  }
  if (plVar7 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  lVar17 = (**(code **)(*plVar7 + 0x18))();
  local_78 = lVar17 + 0x18;
LAB_1400bf776:
  iVar16 = *(int *)(local_78 + -0x10);
  lVar17 = local_78;
  do {
    if (iVar16 == 0) {
      local_98 = 0;
      uStack_90 = 0;
      local_88 = 0;
      uVar12 = (longlong)puStack_68 - (longlong)local_70 >> 5;
      if (uVar12 != 0) {
        if (0x7ffffffffffffff < uVar12) {
                    /* WARNING: Subroutine does not return */
          FUN_1400092c0();
        }
        uVar12 = uVar12 * 0x20;
        if (uVar12 != 0) {
          if (uVar12 < 0x1000) {
            uVar14 = FUN_1400f3188(uVar12);
          }
          else {
            if (uVar12 + 0x27 <= uVar12) {
                    /* WARNING: Subroutine does not return */
              FUN_140002740();
            }
            lVar18 = FUN_1400f3188();
            if (lVar18 == 0) {
                    /* WARNING: Subroutine does not return */
              FUN_1402a2d34();
            }
            uVar14 = lVar18 + 0x27U & 0xffffffffffffffe0;
            *(longlong *)(uVar14 - 8) = lVar18;
          }
        }
        puVar4 = puStack_68;
        local_88 = uVar12 + uVar14;
        local_a0 = &local_98;
        local_48 = &local_98;
        local_98 = uVar14;
        uStack_90 = uVar14;
        local_58 = uVar14;
        for (puVar15 = local_70; uStack_50 = uVar14, puVar15 != puVar4; puVar15 = puVar15 + 4) {
          FUN_1400034a0(uVar14,puVar15);
          uVar14 = uVar14 + 0x20;
        }
        uStack_90 = uVar14;
      }
      FUN_1400ed840(param_1 + 0x408,&local_98);
      LOCK();
      piVar1 = (int *)(lVar17 + -8);
      iVar6 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar6 < 2) {
        (**(code **)(**(longlong **)(lVar17 + -0x18) + 8))();
      }
      LOCK();
      pwVar2 = local_80 + -4;
      iVar6 = *(int *)pwVar2;
      *(int *)pwVar2 = *(int *)pwVar2 + -1;
      UNLOCK();
      if (iVar6 < 2) {
        (**(code **)(**(longlong **)(local_80 + -0xc) + 8))();
      }
      FUN_14002b460(&local_70);
      *(undefined4 *)(param_1 + 0x248) = *(undefined4 *)(param_1 + 0x1e8);
      *(undefined4 *)(param_1 + 0x24c) = *(undefined4 *)(param_1 + 0x1ec);
      *(undefined1 *)(param_1 + 0x250) = *(undefined1 *)(param_1 + 0x1f0);
      *(undefined1 *)(param_1 + 0x251) = *(undefined1 *)(param_1 + 0x1f1);
      *(undefined4 *)(param_1 + 0x254) = *(undefined4 *)(param_1 + 500);
      *(undefined4 *)(param_1 + 600) = *(undefined4 *)(param_1 + 0x1f8);
      *(undefined4 *)(param_1 + 0x25c) = *(undefined4 *)(param_1 + 0x1fc);
      *(undefined1 *)(param_1 + 0x260) = *(undefined1 *)(param_1 + 0x200);
      *(undefined1 *)(param_1 + 0x261) = *(undefined1 *)(param_1 + 0x201);
      *(undefined1 *)(param_1 + 0x262) = *(undefined1 *)(param_1 + 0x202);
      *(undefined1 *)(param_1 + 0x263) = *(undefined1 *)(param_1 + 0x203);
      *(undefined4 *)(param_1 + 0x264) = *(undefined4 *)(param_1 + 0x204);
      plVar7 = (longlong *)(param_1 + 0x208);
      if ((longlong *)(param_1 + 0x268) != plVar7) {
        if (7 < *(ulonglong *)(param_1 + 0x220)) {
          plVar7 = (longlong *)*plVar7;
        }
        FUN_14000cf80((longlong *)(param_1 + 0x268),plVar7,*(undefined8 *)(param_1 + 0x218));
      }
      plVar7 = (longlong *)(param_1 + 0x228);
      if ((longlong *)(param_1 + 0x288) != plVar7) {
        if (7 < *(ulonglong *)(param_1 + 0x240)) {
          plVar7 = (longlong *)*plVar7;
        }
        FUN_14000cf80((longlong *)(param_1 + 0x288),plVar7,*(undefined8 *)(param_1 + 0x238));
      }
      return;
    }
    if (puStack_68 == local_60) {
      FUN_1400c25d0(&local_70,puStack_68,&local_78);
      lVar17 = local_78;
    }
    else {
      *puStack_68 = 0;
      puStack_68[1] = 0;
      puStack_68[2] = 0;
      puStack_68[3] = 0;
      lVar18 = -1;
      do {
        lVar18 = lVar18 + 1;
      } while (*(short *)(lVar17 + lVar18 * 2) != 0);
      FUN_140003b50(puStack_68,lVar17);
      puStack_68 = puStack_68 + 4;
    }
    if (iVar6 < 0) {
                    /* WARNING: Subroutine does not return */
      FUN_140005e10(0x80070057);
    }
    pwVar2 = local_80 + iVar6;
    pwVar3 = local_80 + *(int *)(local_80 + -8);
    if (pwVar2 < pwVar3) {
      local_a0 = (ulonglong *)wcsspn(pwVar2,L";");
      if (pwVar3 <= pwVar2 + (int)local_a0) goto LAB_1400bf845;
      sVar9 = wcscspn(pwVar2 + (int)local_a0,L";");
      iVar16 = (int)local_a0 + iVar6;
      iVar6 = iVar16 + 1 + (int)sVar9;
      FUN_14009d190(&local_80,&local_a8,iVar16,sVar9 & 0xffffffff);
    }
    else {
LAB_1400bf845:
      iVar6 = -1;
      if ((*(longlong **)(local_80 + -0xc) == (longlong *)0x0) ||
         (plVar7 = (longlong *)(**(code **)(**(longlong **)(local_80 + -0xc) + 0x20))(),
         plVar7 == (longlong *)0x0)) {
        plVar7 = (longlong *)FUN_140101490();
        plVar7 = (longlong *)(**(code **)(*plVar7 + 0x20))(plVar7);
      }
      if (plVar7 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
        FUN_140005e10(0x80004005);
      }
      local_a8 = (**(code **)(*plVar7 + 0x18))(plVar7);
      local_a8 = local_a8 + 0x18;
    }
    lVar18 = local_a8;
    plVar7 = (longlong *)(lVar17 + -0x18);
    if ((longlong *)(local_a8 + -0x18) != plVar7) {
      if ((*(int *)(lVar17 + -8) < 0) || (*(longlong *)(local_a8 + -0x18) != *plVar7)) {
        FUN_140005a10(&local_78,local_a8,*(undefined4 *)(local_a8 + -0x10));
        lVar17 = local_78;
      }
      else {
        lVar11 = FUN_140008cf0();
        LOCK();
        piVar1 = (int *)(lVar17 + -8);
        iVar16 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar16 < 2) {
          (**(code **)(*(longlong *)*plVar7 + 8))((longlong *)*plVar7,plVar7);
        }
        local_78 = lVar11 + 0x18;
        lVar17 = local_78;
      }
    }
    LOCK();
    piVar1 = (int *)(lVar18 + -8);
    iVar16 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar16 < 2) {
      (**(code **)(**(longlong **)(lVar18 + -0x18) + 8))();
    }
    iVar16 = *(int *)(lVar17 + -0x10);
  } while( true );
}


=== MRUFiles @ FUN_1400be0b0 1400be0b0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400be0b0(longlong param_1,undefined8 param_2,undefined8 param_3)

{
  int *piVar1;
  uint uVar2;
  undefined8 *puVar3;
  longlong *plVar4;
  longlong lVar5;
  undefined8 *puVar6;
  ulonglong uVar7;
  int iVar8;
  undefined8 *puVar9;
  undefined8 ***pppuVar10;
  ulonglong *puVar11;
  undefined1 auStack_a8 [32];
  int local_88;
  undefined8 local_78;
  undefined8 ***local_70 [3];
  ulonglong local_58;
  ulonglong local_50;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_a8;
  local_78 = param_3;
  FUN_14016a620(param_1,L"Settings",L"ConfVersion",1);
  FUN_14016a620(param_1,L"Settings",L"LockToolbars",*(undefined1 *)(param_1 + 0x1dd));
  FUN_14016a620(param_1,L"Settings",L"PlaybackRate",*(undefined4 *)(param_1 + 0x1e0));
  FUN_14016a620(param_1,L"Settings",L"MRUFiles",*(undefined4 *)(param_1 + 0x1ec));
  FUN_14016a620(param_1,L"Settings",L"PrettyUgc",*(undefined1 *)(param_1 + 0x1f0));
  FUN_14016a620(param_1,L"Settings",L"EnableAntialias",*(undefined1 *)(param_1 + 0x1f1));
  FUN_14016a620(param_1,L"Settings",L"GhostNote",*(undefined1 *)(param_1 + 0x202));
  FUN_14016a620(param_1,L"Settings",L"ForceFixedJudgment",*(undefined1 *)(param_1 + 0x203));
  FUN_14016a620(param_1,L"Settings",L"ConvertNextChart",*(undefined4 *)(param_1 + 0x204));
  plVar4 = (longlong *)(param_1 + 0x208);
  if (7 < *(ulonglong *)(param_1 + 0x220)) {
    plVar4 = (longlong *)*plVar4;
  }
  FUN_14016a748(param_1,L"Settings",L"DefaultNotesDesigner",plVar4);
  FUN_1400034a0(local_70,param_1 + 0x228);
  pppuVar10 = local_70;
  if (7 < local_58) {
    pppuVar10 = local_70[0];
  }
  FUN_14016a748(param_1,L"Settings",L"UmiguriAppDir",pppuVar10);
  FUN_140002a40(local_70);
  FUN_14016a620(param_1,L"Settings",L"PlayVolumeBGM",*(undefined4 *)(param_1 + 500));
  FUN_14016a620(param_1,L"Settings",L"PlayVolumeNote",*(undefined4 *)(param_1 + 0x1f8));
  FUN_14016a620(param_1,L"Settings",L"PlayVolumeMet",*(undefined4 *)(param_1 + 0x1fc));
  FUN_14016a620(param_1,L"Settings",L"PlayHighPerformance",*(undefined1 *)(param_1 + 0x200));
  FUN_14016a620(param_1,L"Settings",L"PlayHighResTimer",*(undefined1 *)(param_1 + 0x201));
  puVar11 = *(ulonglong **)(param_1 + 0x2b8);
  if (puVar11 == *(ulonglong **)(param_1 + 0x2c0)) {
    local_50 = local_50 & 0xffffffff00000000;
    local_88 = 0;
    puVar11 = &local_50;
  }
  else {
    local_88 = (int)*(ulonglong **)(param_1 + 0x2c0) - (int)puVar11;
  }
  FUN_14016a4ec(param_1,L"Settings",L"LastProofreadItems",puVar11);
  FUN_14016a620(param_1,L"Settings",L"LastProofreadTemplateIndex",*(undefined4 *)(param_1 + 0x2d0));
  plVar4 = (longlong *)FUN_140101490();
  if (plVar4 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  lVar5 = (**(code **)(*plVar4 + 0x18))(plVar4);
  uVar7 = lVar5 + 0x18;
  puVar9 = *(undefined8 **)(param_1 + 0x408);
  puVar3 = *(undefined8 **)(param_1 + 0x410);
  local_50 = uVar7;
  if (puVar9 != puVar3) {
    do {
      if (*(char *)(puVar9 + 0x10) != '\0') {
        puVar6 = puVar9;
        if (7 < (ulonglong)puVar9[3]) {
          puVar6 = (undefined8 *)*puVar9;
        }
        if (puVar6 == (undefined8 *)0x0) {
          lVar5 = 0;
        }
        else {
          lVar5 = -1;
          do {
            lVar5 = lVar5 + 1;
          } while (*(short *)((longlong)puVar6 + lVar5 * 2) != 0);
        }
        FUN_1400c2e00(&local_50,puVar6,lVar5);
        uVar2 = *(uint *)(local_50 - 0x10);
        iVar8 = uVar2 + 1;
        if (iVar8 < 0) {
LAB_1400be490:
                    /* WARNING: Subroutine does not return */
          FUN_140005e10(0x80070057);
        }
        if ((int)(*(int *)(local_50 - 0xc) - iVar8 | 1U - *(int *)(local_50 - 8)) < 0) {
          FUN_140005da0(&local_50,iVar8);
        }
        *(undefined2 *)(local_50 + (ulonglong)uVar2 * 2) = 0x3b;
        if (*(int *)(local_50 - 0xc) < iVar8) goto LAB_1400be490;
        *(int *)(local_50 - 0x10) = iVar8;
        *(undefined2 *)(local_50 + (longlong)iVar8 * 2) = 0;
        uVar7 = local_50;
      }
      puVar9 = puVar9 + 0x16;
    } while (puVar9 != puVar3);
    param_3 = local_78;
  }
  FUN_14016a748(param_1,L"Settings",L"Plugins",uVar7);
  LOCK();
  piVar1 = (int *)(uVar7 - 8);
  iVar8 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar8 < 2) {
    (**(code **)(**(longlong **)(uVar7 - 0x18) + 8))();
  }
  FUN_14016a014(param_1,param_2,param_3);
  return;
}


