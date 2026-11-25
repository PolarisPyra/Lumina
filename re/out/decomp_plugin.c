=== MargretePluginGetInfo @ FUN_1400ee160 1400ee160

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400ee160(longlong *param_1)

{
  longlong lVar1;
  DWORD dwMessageId;
  HMODULE hModule;
  longlong lVar2;
  longlong lVar3;
  FARPROC pFVar4;
  INT_PTR IVar5;
  int iVar6;
  undefined8 ****ppppuVar7;
  ulonglong *puVar8;
  wchar_t *pwVar9;
  ulonglong *puVar10;
  longlong lVar11;
  longlong lVar12;
  undefined4 uVar13;
  undefined1 auStackY_4d8 [32];
  HLOCAL local_498;
  undefined8 ****local_490;
  undefined8 uStack_488;
  undefined8 local_480;
  ulonglong local_478;
  undefined8 local_470;
  undefined8 uStack_468;
  undefined8 local_460;
  undefined8 uStack_458;
  undefined8 local_450;
  undefined8 uStack_448;
  undefined8 local_440;
  undefined1 local_438 [1024];
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStackY_4d8;
  lVar11 = *param_1;
  lVar1 = param_1[1];
  if (lVar11 != lVar1) {
    puVar8 = (ulonglong *)(lVar11 + 0x38);
    lVar12 = lVar11 + 0x88;
    do {
      if (((char)puVar8[9] != '\0') && (puVar8[0xe] == 0)) {
        uVar13 = FUN_1400034a0(&local_490,lVar12);
        hModule = (HMODULE)FUN_1400c1020(uVar13,&local_490);
        FUN_140002a40(&local_490);
        if (hModule == (HMODULE)0x0) {
          dwMessageId = GetLastError();
          if (0 < (int)dwMessageId) {
            dwMessageId = dwMessageId & 0xffff | 0x80070000;
          }
          local_498 = (HLOCAL)0x0;
          *(undefined1 *)(puVar8 + 9) = 0;
          uStack_488 = 0;
          local_480 = 0;
          local_478 = 7;
          local_490 = (undefined8 ****)0x0;
          FUN_1400030b0(&local_490);
          FormatMessageW(0x1300,(LPCVOID)0x0,dwMessageId,0x400,(LPWSTR)&local_498,0,(va_list *)0x0);
          lVar3 = -1;
          do {
            lVar2 = lVar3;
            lVar3 = lVar2 + 1;
          } while (*(short *)((longlong)local_498 + lVar3 * 2) != 0);
          iVar6 = (int)lVar2 + -1;
          if (-1 < iVar6) {
            lVar3 = (longlong)iVar6;
            do {
              if ((*(short *)((longlong)local_498 + lVar3 * 2) == 0xd) &&
                 (*(short *)((longlong)local_498 + lVar3 * 2 + 2) == 10)) {
                *(undefined2 *)((longlong)local_498 + (longlong)iVar6 * 2) = 0;
                *(undefined2 *)((longlong)local_498 + (longlong)iVar6 * 2 + 2) = 0;
                break;
              }
              iVar6 = iVar6 + -1;
              lVar3 = lVar3 + -1;
            } while (-1 < lVar3);
          }
          ppppuVar7 = &local_490;
          if (7 < local_478) {
            ppppuVar7 = local_490;
          }
          FUN_1400e7c10(ppppuVar7,local_480,local_480,
                        L"Failed to load plugin (0x%08X)\r\n%s\r\nName: %s\r\nModule path: %s");
          if (local_498 != (HLOCAL)0x0) {
            LocalFree(local_498);
          }
          local_498 = (HLOCAL)0x0;
          ppppuVar7 = &local_490;
          if (7 < local_478) {
            ppppuVar7 = local_490;
          }
          FUN_140100198(ppppuVar7,0x80000010,0);
          FUN_140002a40(&local_490);
        }
        else {
          pFVar4 = GetProcAddress(hModule,"MargretePluginGetInfo");
          if (pFVar4 == (FARPROC)0x0) {
            *(undefined1 *)(puVar8 + 9) = 0;
            FUN_1402d2e00(local_438,0,0x400);
            puVar10 = puVar8 + -3;
            if (7 < *puVar8) {
              puVar10 = (ulonglong *)*puVar10;
            }
            pwVar9 = 
            L"Failed to read plugin info\r\nFunction: MargretePluginGetInfo\r\nName: %s\r\nModule path: %s"
            ;
          }
          else {
            local_470 = 0;
            uStack_468 = 0;
            local_460 = 0;
            uStack_458 = 0;
            local_450 = 0;
            uStack_448 = 0;
            local_440 = 0;
            (*pFVar4)(&local_470);
            if ((int)local_470 == 2) {
              pFVar4 = GetProcAddress(hModule,"MargretePluginCommandCreate");
              if (pFVar4 != (FARPROC)0x0) {
                IVar5 = (*pFVar4)(puVar8 + 0xe);
                *(bool *)(puVar8 + 9) = (int)IVar5 != 0;
                goto LAB_1400ee48f;
              }
              *(undefined1 *)(puVar8 + 9) = 0;
              FUN_1402d2e00(local_438,0,0x400);
              puVar10 = puVar8 + -3;
              if (7 < *puVar8) {
                puVar10 = (ulonglong *)*puVar10;
              }
              pwVar9 = 
              L"Failed to create plugin instance\r\nFunction: MargretePluginCommandCreate\r\nName: %s\r\nModule path: %s"
              ;
            }
            else {
              *(undefined1 *)(puVar8 + 9) = 0;
              FUN_1402d2e00(local_438,0,0x400);
              puVar10 = puVar8 + -3;
              if (7 < *puVar8) {
                puVar10 = (ulonglong *)*puVar10;
              }
              pwVar9 = L"This SDK version is not supported\r\nName: %s\r\nModule path: %s";
            }
          }
          FUN_1400ee4e0(local_438,0x1ff,pwVar9,puVar10);
          FUN_140100198(local_438,0x80000010,0);
        }
      }
LAB_1400ee48f:
      lVar11 = lVar11 + 0xb0;
      puVar8 = puVar8 + 0x16;
      lVar12 = lVar12 + 0xb0;
    } while (lVar11 != lVar1);
  }
  return;
}


=== plugins @ FUN_1400ed840 1400ed840

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400ed840(longlong param_1,longlong *param_2)

{
  int *piVar1;
  undefined8 *****pppppuVar2;
  longlong *plVar3;
  short *psVar4;
  undefined8 *puVar5;
  code *pcVar6;
  short *psVar7;
  int iVar8;
  undefined4 uVar9;
  undefined8 uVar10;
  short *psVar11;
  LPCWSTR ****pppppWVar12;
  short *****pppppsVar13;
  undefined8 *****pppppuVar14;
  LPCWSTR pWVar15;
  short *****pppppsVar16;
  short sVar17;
  short *psVar18;
  ulonglong uVar19;
  short *****pppppsVar20;
  longlong lVar21;
  undefined8 *puVar22;
  longlong lVar23;
  undefined8 *puVar24;
  longlong *plVar25;
  longlong *plVar26;
  longlong lVar27;
  longlong *plVar28;
  bool bVar29;
  undefined4 extraout_XMM0_Da;
  undefined1 auStackY_a58 [32];
  short *****local_a20;
  undefined8 uStack_a18;
  longlong local_a10;
  ulonglong uStack_a08;
  undefined8 local_a00;
  undefined8 uStack_9f8;
  undefined8 local_9f0;
  undefined8 local_9e8;
  longlong *local_9e0;
  longlong local_9d8;
  undefined1 local_9d0 [8];
  int local_9c8;
  undefined8 local_9c0;
  undefined8 uStack_9b8;
  undefined8 local_9b0;
  undefined8 local_9a8;
  short *****local_998;
  longlong local_990;
  undefined *local_988;
  undefined8 local_980;
  longlong *local_978;
  longlong local_968;
  longlong *plStack_960;
  short *****local_958;
  undefined8 uStack_950;
  longlong local_948;
  ulonglong uStack_940;
  undefined8 local_938;
  undefined8 uStack_930;
  undefined8 local_928;
  undefined8 local_920;
  undefined8 local_918;
  undefined8 uStack_910;
  undefined8 local_908;
  undefined8 local_900;
  short *****local_8f8;
  undefined8 uStack_8f0;
  longlong local_8e8;
  ulonglong local_8e0;
  undefined1 local_8d8;
  undefined8 *****local_8d0;
  undefined8 uStack_8c8;
  longlong local_8c0;
  ulonglong local_8b8;
  longlong *local_8b0;
  LPCWSTR ****local_8a8 [3];
  ulonglong local_890;
  longlong local_888;
  longlong *plStack_880;
  undefined8 local_878;
  undefined8 uStack_870;
  undefined1 local_868 [32];
  WCHAR local_848 [22];
  short local_81c;
  short local_81a;
  short local_818;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStackY_a58;
  local_9c0 = 0;
  uStack_9b8 = 0;
  local_9b0 = 0;
  local_9a8 = 0;
  local_9e0 = param_2;
  local_9d8 = param_1;
  local_978 = param_2;
  FUN_140003b50(&local_9c0,L"plugins",7);
  FUN_14000ce10(local_868,&DAT_140406880,&local_9c0);
  FUN_140002a40(&local_9c0);
  local_888 = 0;
  plStack_880 = (longlong *)0x0;
  iVar8 = FUN_1400ef200(&local_888,local_868);
  plVar28 = plStack_880;
  if (iVar8 != 0) {
LAB_1400ee133:
    FUN_1400efd00("directory_iterator::directory_iterator",iVar8,local_868);
LAB_1400ee149:
    FUN_1400efd00("directory_entry::status");
    pcVar6 = (code *)swi(3);
    (*pcVar6)();
    return;
  }
  if (plStack_880 != (longlong *)0x0) {
    LOCK();
    *(int *)(plStack_880 + 1) = (int)plStack_880[1] + 1;
    UNLOCK();
    LOCK();
    *(int *)(plStack_880 + 1) = (int)plStack_880[1] + 1;
    UNLOCK();
  }
  local_878 = 0;
  uStack_870 = 0;
  local_968 = local_888;
  plStack_960 = plStack_880;
  if (plStack_880 != (longlong *)0x0) {
    LOCK();
    plVar26 = plStack_880 + 1;
    lVar27 = *plVar26;
    *(int *)plVar26 = (int)*plVar26 + -1;
    UNLOCK();
    if ((int)lVar27 == 1) {
      (**(code **)*plStack_880)(plStack_880);
      LOCK();
      piVar1 = (int *)((longlong)plVar28 + 0xc);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 == 1) {
        (**(code **)(*plVar28 + 8))(plVar28);
      }
    }
  }
  plVar26 = plStack_960;
  lVar27 = local_968;
LAB_1400ed970:
  do {
    plVar25 = plVar26;
    if (lVar27 == 0) {
      if (plVar25 != (longlong *)0x0) {
        LOCK();
        plVar26 = plVar25 + 1;
        lVar27 = *plVar26;
        *(int *)plVar26 = (int)*plVar26 + -1;
        UNLOCK();
        if ((int)lVar27 == 1) {
          (**(code **)*plVar25)(plVar25);
          LOCK();
          piVar1 = (int *)((longlong)plVar25 + 0xc);
          iVar8 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar8 == 1) {
            (**(code **)(*plVar25 + 8))(plVar25);
          }
        }
      }
      if (plVar28 != (longlong *)0x0) {
        LOCK();
        plVar26 = plVar28 + 1;
        lVar27 = *plVar26;
        *(int *)plVar26 = (int)*plVar26 + -1;
        UNLOCK();
        if ((int)lVar27 == 1) {
          (**(code **)*plVar28)(plVar28);
          LOCK();
          piVar1 = (int *)((longlong)plVar28 + 0xc);
          iVar8 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar8 == 1) {
            (**(code **)(*plVar28 + 8))(plVar28);
          }
        }
      }
      FUN_1400ee160(param_1);
      FUN_140002a40(local_868);
      FUN_14002b460(param_2);
      return;
    }
    FUN_1400eebb0(lVar27,local_9d0);
    if ((local_9c8 != 0) && ((local_9d0._0_4_ - 1U & 0xfffffff7) != 0)) goto LAB_1400ee149;
    if (local_9d0._0_4_ == 2) {
      local_a20 = (short *****)0x0;
      uStack_a18 = 0;
      local_a10 = 0;
      uStack_a08 = 0;
      FUN_140003b50(&local_a20,L".ini",4);
      pppppuVar2 = (undefined8 *****)(lVar27 + 0x20);
      uVar10 = FUN_14002b980(pppppuVar2,&local_a00);
      local_998 = (short *****)&local_a20;
      if (7 < uStack_a08) {
        local_998 = local_a20;
      }
      local_990 = local_a10;
      iVar8 = FUN_14000c660(uVar10,&local_998);
      FUN_140002a40(&local_a00);
      FUN_140002a40(&local_a20);
      param_2 = local_9e0;
      if (iVar8 == 0) {
        uStack_950 = 0;
        local_948 = 0;
        uStack_940 = 7;
        local_958 = (short *****)0x0;
        uStack_930 = 0;
        local_928 = 0;
        local_920 = 7;
        local_938 = 0;
        uStack_910 = 0;
        local_908 = 0;
        local_900 = 7;
        local_918 = 0;
        uStack_8f0 = 0;
        local_8e8 = 0;
        local_8e0 = 7;
        local_8f8 = (short *****)0x0;
        local_8d8 = 0;
        uStack_8c8 = 0;
        local_8c0 = 0;
        local_8b8 = 7;
        local_8d0 = (undefined8 *****)0x0;
        local_8b0 = (longlong *)0x0;
        if (&local_8d0 != (undefined8 ******)pppppuVar2) {
          pppppuVar14 = pppppuVar2;
          if (7 < *(ulonglong *)(lVar27 + 0x38)) {
            pppppuVar14 = (undefined8 *****)*pppppuVar2;
          }
          FUN_14000cf80(&local_8d0,pppppuVar14,*(undefined8 *)(lVar27 + 0x30));
        }
        uVar9 = __std_fs_code_page();
        local_988 = &DAT_1403981dc;
        local_980 = 4;
        FUN_1400eea50(&local_a00,uVar9,&local_988);
        FUN_1400e7ab0(&local_8d0,&local_a00);
        FUN_140002a40(&local_a00);
        pppppuVar14 = &local_8d0;
        if (7 < local_8b8) {
          pppppuVar14 = local_8d0;
        }
        psVar4 = (short *)((longlong)pppppuVar14 + local_8c0 * 2);
        psVar11 = (short *)FUN_14000cac0(pppppuVar14,psVar4);
        psVar18 = psVar4;
        if (psVar11 != psVar4) {
          do {
            psVar7 = psVar4;
            if ((*psVar11 != 0x5c) && (*psVar11 != 0x2f)) break;
            psVar11 = psVar11 + 1;
          } while (psVar11 != psVar4);
          do {
            psVar18 = psVar7;
            if (psVar11 == psVar18) break;
            sVar17 = psVar18[-1];
            if ((sVar17 == 0x5c) || (psVar7 = psVar18 + -1, sVar17 == 0x2f)) break;
          } while( true );
        }
        local_a00 = 0;
        uStack_9f8 = 0;
        local_9f0 = 0;
        local_9e8 = 0;
        FUN_140003b50(&local_a00,psVar18,(longlong)psVar4 - (longlong)psVar18 >> 1);
        FUN_1400034a0(&local_a20,&local_a00);
        if (7 < uStack_940) {
          if (0xfff < uStack_940 * 2 + 2) {
            if (0x1f < (ulonglong)((longlong)local_958 + (-8 - (longlong)local_958[-1]))) {
                    /* WARNING: Subroutine does not return */
              FUN_1402a2d34(local_958[-1],uStack_940 * 2 + 0x29);
            }
          }
          FUN_140004c40();
        }
        local_958 = local_a20;
        uStack_950 = uStack_a18;
        local_948 = local_a10;
        uStack_940 = uStack_a08;
        sVar17 = 0;
        local_a10 = 0;
        uStack_a08 = 7;
        local_a20 = (short *****)((ulonglong)local_a20 & 0xffffffffffff0000);
        FUN_140002a40(&local_a20);
        FUN_140002a40(&local_a00);
        FUN_1400034a0(local_8a8,pppppuVar2);
        pppppWVar12 = (LPCWSTR ****)local_8a8;
        if (7 < local_890) {
          pppppWVar12 = local_8a8[0];
        }
        pWVar15 = (LPCWSTR)&DAT_1404068c0;
        if (7 < DAT_1404068d8) {
          pWVar15 = DAT_1404068c0;
        }
        GetPrivateProfileStringW(pWVar15,L"title",L"",local_848,0x400,(LPCWSTR)pppppWVar12);
        lVar21 = -1;
        do {
          lVar21 = lVar21 + 1;
        } while (local_848[lVar21] != L'\0');
        FUN_14000cf80(&local_938,local_848);
        pppppWVar12 = (LPCWSTR ****)local_8a8;
        if (7 < local_890) {
          pppppWVar12 = local_8a8[0];
        }
        pWVar15 = (LPCWSTR)&DAT_1404068c0;
        if (7 < DAT_1404068d8) {
          pWVar15 = DAT_1404068c0;
        }
        GetPrivateProfileStringW(pWVar15,L"dev",L"",local_848,0x400,(LPCWSTR)pppppWVar12);
        lVar21 = -1;
        do {
          lVar21 = lVar21 + 1;
        } while (local_848[lVar21] != L'\0');
        FUN_14000cf80(&local_918,local_848);
        pppppWVar12 = (LPCWSTR ****)local_8a8;
        if (7 < local_890) {
          pppppWVar12 = local_8a8[0];
        }
        pWVar15 = (LPCWSTR)&DAT_1404068c0;
        if (7 < DAT_1404068d8) {
          pWVar15 = DAT_1404068c0;
        }
        GetPrivateProfileStringW(pWVar15,L"desc",L"",local_848,0x400,(LPCWSTR)pppppWVar12);
        lVar21 = -1;
        do {
          lVar21 = lVar21 + 1;
        } while (local_848[lVar21] != L'\0');
        FUN_14000cf80(&local_8f8,local_848);
        param_1 = local_9d8;
        param_2 = local_9e0;
        pppppsVar13 = (short *****)&local_8f8;
        uVar19 = local_8e0;
        pppppsVar20 = local_8f8;
        if (7 < local_8e0) {
          pppppsVar13 = local_8f8;
        }
        while( true ) {
          plVar28 = plStack_880;
          pppppsVar16 = (short *****)&local_8f8;
          if (7 < uVar19) {
            pppppsVar16 = pppppsVar20;
          }
          if (pppppsVar13 == (short *****)((longlong)pppppsVar16 + local_8e8 * 2)) break;
          if ((sVar17 == 0x5c) && (*(short *)pppppsVar13 == 0x6e)) {
            ((short *)((longlong)pppppsVar13 + -2))[0] = 0xd;
            ((short *)((longlong)pppppsVar13 + -2))[1] = 10;
            uVar19 = local_8e0;
            pppppsVar20 = local_8f8;
          }
          sVar17 = *(short *)pppppsVar13;
          pppppsVar13 = (short *****)((longlong)pppppsVar13 + 2);
        }
        puVar5 = (undefined8 *)local_9e0[1];
        puVar24 = (undefined8 *)*local_9e0;
        bVar29 = puVar24 == puVar5;
        if (!bVar29) {
          do {
            pppppsVar13 = (short *****)&local_958;
            if (7 < uStack_940) {
              pppppsVar13 = local_958;
            }
            lVar21 = puVar24[2];
            puVar22 = puVar24;
            if (7 < (ulonglong)puVar24[3]) {
              puVar22 = (undefined8 *)*puVar24;
            }
            if (lVar21 == local_948) {
              if (lVar21 == 0) break;
              lVar23 = (longlong)puVar22 - (longlong)pppppsVar13;
              while (*(short *)(lVar23 + (longlong)pppppsVar13) == *(short *)pppppsVar13) {
                pppppsVar13 = (short *****)((longlong)pppppsVar13 + 2);
                lVar21 = lVar21 + -1;
                if (lVar21 == 0) goto LAB_1400edeaf;
              }
            }
            puVar24 = puVar24 + 4;
          } while (puVar24 != puVar5);
LAB_1400edeaf:
          bVar29 = puVar24 == puVar5;
        }
        local_8d8 = !bVar29;
        lVar21 = *(longlong *)(local_9d8 + 8);
        if (lVar21 == *(longlong *)(local_9d8 + 0x10)) {
          FUN_1400ee550(local_9d8,lVar21,&local_958);
        }
        else {
          FUN_1400034a0(lVar21,&local_958);
          FUN_1400034a0(lVar21 + 0x20,&local_938);
          FUN_1400034a0(lVar21 + 0x40,&local_918);
          FUN_1400034a0(lVar21 + 0x60,&local_8f8);
          *(undefined1 *)(lVar21 + 0x80) = local_8d8;
          FUN_1400034a0(lVar21 + 0x88,&local_8d0);
          *(undefined8 *)(lVar21 + 0xa8) = 0;
          *(longlong **)(lVar21 + 0xa8) = local_8b0;
          if (local_8b0 != (longlong *)0x0) {
            (**(code **)*local_8b0)();
          }
          *(longlong *)(param_1 + 8) = *(longlong *)(param_1 + 8) + 0xb0;
        }
        FUN_140002a40(local_8a8);
        if (local_8b0 != (longlong *)0x0) {
          (**(code **)(*local_8b0 + 8))();
        }
        FUN_140002a40(&local_8d0);
        FUN_140002a40(&local_8f8);
        FUN_140002a40(&local_918);
        FUN_140002a40(&local_938);
        FUN_140002a40(&local_958);
      }
    }
    do {
      lVar21 = 0;
      iVar8 = FUN_1400f28d4(*(undefined8 *)(lVar27 + 0x40),local_848);
      if (iVar8 == 0x12) {
        local_968 = 0;
        plVar26 = (longlong *)0x0;
        plStack_960 = (longlong *)0x0;
        lVar27 = lVar21;
        if (plVar25 != (longlong *)0x0) {
          LOCK();
          plVar3 = plVar25 + 1;
          lVar21 = *plVar3;
          *(int *)plVar3 = (int)*plVar3 + -1;
          UNLOCK();
          if ((int)lVar21 == 1) {
            (**(code **)*plVar25)(plVar25);
            LOCK();
            piVar1 = (int *)((longlong)plVar25 + 0xc);
            iVar8 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar8 == 1) {
              (**(code **)(*plVar25 + 8))(plVar25);
            }
          }
        }
        goto LAB_1400ed970;
      }
      if (iVar8 != 0) {
        iVar8 = FUN_1400eedc0(extraout_XMM0_Da,iVar8);
        goto LAB_1400ee133;
      }
    } while ((local_81c == 0x2e) && ((local_81a == 0 || ((local_81a == 0x2e && (local_818 == 0))))))
    ;
    FUN_1400ef0c0(lVar27,local_848);
    plVar26 = plVar25;
  } while( true );
}


