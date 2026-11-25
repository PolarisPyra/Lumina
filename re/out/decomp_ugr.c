=== UMIGURI Course Rule File (*.ugr)|*.ugr|| @ FUN_14002ef90 14002ef90

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14002ef90(longlong *param_1)

{
  int *piVar1;
  int iVar2;
  char cVar3;
  undefined4 *puVar4;
  HRESULT HVar5;
  int iVar6;
  int extraout_EAX;
  int extraout_EAX_00;
  longlong lVar7;
  longlong *plVar8;
  longlong lVar9;
  longlong *plVar10;
  undefined8 *puVar11;
  longlong *plVar12;
  longlong *plVar13;
  undefined8 uVar14;
  LRESULT LVar15;
  undefined8 *puVar16;
  ulonglong uVar17;
  undefined *puVar18;
  undefined *puVar19;
  undefined8 *****pppppuVar20;
  undefined4 *puVar21;
  uint uVar22;
  undefined4 extraout_XMM0_Da;
  undefined4 extraout_XMM0_Da_00;
  undefined4 extraout_XMM0_Da_01;
  undefined4 uVar23;
  undefined4 extraout_XMM0_Da_02;
  undefined1 auStack_808 [32];
  uint local_7e8;
  wchar_t *local_7e0;
  longlong *local_7d8;
  uint local_7d0;
  uint local_7c8;
  uint local_7c0;
  uint local_7b8;
  uint local_7b0;
  uint local_7a8;
  uint local_7a0;
  undefined4 local_798;
  longlong *local_790;
  longlong *local_788;
  undefined8 *****local_780;
  undefined8 uStack_778;
  undefined8 local_770;
  ulonglong local_768;
  longlong *local_760;
  GUID local_758;
  undefined8 local_748;
  undefined8 *****local_740;
  undefined8 uStack_738;
  longlong local_730;
  ulonglong local_728;
  undefined8 local_720;
  undefined8 uStack_718;
  undefined8 local_710;
  undefined8 uStack_708;
  undefined8 local_700;
  undefined8 uStack_6f8;
  undefined1 local_6e8 [16];
  undefined1 local_6d8 [32];
  longlong *local_6b8;
  longlong *local_6b0;
  longlong *local_698;
  ulonglong *local_690;
  int *local_680;
  ulonglong local_668;
  ulonglong local_660;
  undefined1 local_5e8 [1424];
  undefined8 local_58;
  undefined8 uStack_50;
  ulonglong local_48;
  undefined8 local_40;
  undefined1 local_35;
  ulonglong local_30;
  
  local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_808;
  local_798 = 0;
  local_790 = param_1;
  FUN_1402d2e00(local_5e8,0,0x590);
  local_7c8 = 1;
  local_7d0 = 0;
  local_7e0 = L"UMIGURI Course Rule File (*.ugr)|*.ugr||";
  local_7e8 = 0x200006;
  local_7d8 = param_1;
  FUN_1401298e8(local_5e8,0,&DAT_14034796c,&DAT_14034796c);
  lVar7 = FUN_14012a628(local_5e8);
  if (lVar7 != 1) goto LAB_14002fe6a;
  local_740 = (undefined8 *****)0x0;
  uStack_738 = 0;
  local_730 = 0;
  local_728 = 0;
  FUN_140003d30(&local_740,&DAT_140347969,0);
  HVar5 = CoCreateGuid(&local_758);
  if (HVar5 == 0) {
    local_35 = 0;
    local_7a0 = (uint)local_758.Data4[7];
    local_7a8 = (uint)local_758.Data4[6];
    local_7b0 = (uint)local_758.Data4[5];
    local_7b8 = (uint)local_758.Data4[4];
    local_7c0 = (uint)local_758.Data4[3];
    local_7c8 = (uint)local_758.Data4[2];
    local_7d0 = (uint)local_758.Data4[1];
    local_7d8 = (longlong *)CONCAT44(local_7d8._4_4_,(uint)local_758.Data4[0]);
    local_7e0 = (wchar_t *)CONCAT44(local_7e0._4_4_,(uint)local_758.Data3);
    local_7e8 = (uint)local_758.Data2;
    FUN_1400397e0(&local_58,0x24,"CRS%08lx%04x%04x%02.2X%02.2X%02.2X%02.2X%02.2X%02.2X%02.2X%02.2X",
                  (ulonglong)local_758.Data1);
    lVar7 = -1;
    do {
      lVar9 = lVar7 + 1;
      lVar7 = lVar7 + 1;
    } while (*(char *)((longlong)&local_58 + lVar9) != '\0');
    FUN_140033ce0(&local_740,&local_58);
  }
  plVar10 = (longlong *)0x0;
  if (local_730 == 0) {
    local_788 = (longlong *)FUN_1400f3188(0x18);
    local_790 = local_788;
    if (local_788 == (longlong *)0x0) {
      local_788 = plVar10;
      uVar23 = extraout_XMM0_Da;
    }
    else {
      *local_788 = 0;
      local_788[1] = 0;
      local_788[2] = 0;
      local_788[1] = 0;
      *(undefined4 *)(local_788 + 2) = 1;
      lVar7 = FUN_14029d840("\n(Could not generate GUID)");
      *local_788 = lVar7;
      uVar23 = extraout_XMM0_Da_00;
    }
    if (local_788 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
      FUN_14029d830(0x8007000e);
    }
    plVar8 = (longlong *)FUN_1400c0ae0(uVar23,&local_758,0x160);
    lVar7 = *plVar8;
    local_760 = (longlong *)0x0;
    plVar8 = (longlong *)FUN_1400f3188(0x18);
    local_790 = plVar8;
    if (plVar8 == (longlong *)0x0) {
      plVar8 = plVar10;
    }
    else {
      *plVar8 = 0;
      plVar8[1] = 0;
      plVar8[2] = 0;
      plVar8[1] = 0;
      *(undefined4 *)(plVar8 + 2) = 1;
      lVar9 = Ordinal_2(lVar7);
      *plVar8 = lVar9;
      if ((lVar9 == 0) && (lVar7 != 0)) {
LAB_14002feac:
                    /* WARNING: Subroutine does not return */
        FUN_14029d830(0x8007000e);
      }
    }
    local_760 = plVar8;
    if (plVar8 == (longlong *)0x0) {
LAB_14002fec2:
                    /* WARNING: Subroutine does not return */
      FUN_14029d830(0x8007000e);
    }
    local_798 = 0x10;
    local_790 = (longlong *)FUN_1400f3188();
    if (local_790 != (longlong *)0x0) {
      *local_790 = 0;
      local_790[1] = 0;
      local_790[2] = 0;
      plVar10 = (longlong *)FUN_140039600(local_790,&local_760,&local_788);
    }
    if (plVar10 == (longlong *)0x0) goto LAB_14002fec2;
    FUN_140039760(&local_760);
    local_760 = plVar10;
    FUN_140100198(*plVar10,0x80000010,0);
    FUN_140039760(&local_760);
    LOCK();
    piVar1 = (int *)(local_758._0_8_ - 8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_758._0_8_ - 0x18) + 8))();
    }
    FUN_140039760(&local_788);
  }
  else {
    local_720 = 0;
    uStack_718 = 0;
    local_710 = 0;
    uStack_708 = 0;
    local_700 = 0;
    uStack_6f8 = 0;
    CStdioFile::CStdioFile((CStdioFile *)&local_720);
    puVar11 = (undefined8 *)FUN_14012a808(local_5e8,&local_758);
    iVar6 = FUN_14012c3c8(&local_720,*puVar11,0x1001,0);
    LOCK();
    piVar1 = (int *)(local_758._0_8_ - 8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    uVar23 = extraout_XMM0_Da_01;
    if (iVar2 < 2) {
      uVar23 = (**(code **)(**(longlong **)(local_758._0_8_ - 0x18) + 8))();
    }
    if (iVar6 == 0) {
      plVar10 = (longlong *)FUN_1400c0ae0(uVar23,&local_790,0x181);
      plVar8 = (longlong *)FUN_1400c0ae0(extraout_XMM0_Da_02,&local_758,0x160);
      local_760 = (longlong *)0x0;
      if ((*(longlong **)(*plVar8 + -0x18) == (longlong *)0x0) ||
         (plVar12 = (longlong *)(**(code **)(**(longlong **)(*plVar8 + -0x18) + 0x20))(),
         plVar12 == (longlong *)0x0)) {
        plVar12 = (longlong *)FUN_140101490();
        plVar12 = (longlong *)(**(code **)(*plVar12 + 0x20))(plVar12);
      }
      if (plVar12 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
        FUN_140005e10(0x80004005);
      }
      lVar7 = (**(code **)(*plVar12 + 0x18))();
      local_760 = (longlong *)(lVar7 + 0x18);
      local_798 = 0x40;
      local_7e8 = 2;
      FUN_140008be0(&local_760,*plVar8,*(undefined4 *)(*plVar8 + -0x10),&DAT_1403484c8);
      plVar12 = local_760;
      local_788 = (longlong *)0x0;
      plVar8 = local_760 + -3;
      if (((longlong *)*plVar8 == (longlong *)0x0) ||
         (plVar13 = (longlong *)(**(code **)(*(longlong *)*plVar8 + 0x20))(),
         plVar13 == (longlong *)0x0)) {
        plVar13 = (longlong *)FUN_140101490();
        plVar13 = (longlong *)(**(code **)(*plVar13 + 0x20))(plVar13);
      }
      if (plVar13 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
        FUN_140005e10(0x80004005);
      }
      lVar7 = (**(code **)(*plVar13 + 0x18))();
      local_788 = (longlong *)(lVar7 + 0x18);
      local_798 = 0x60;
      local_7e8 = *(uint *)(*plVar10 + -0x10);
      FUN_140008be0(&local_788,plVar12,(int)plVar12[-2]);
      plVar13 = local_788;
      FUN_140100198(local_788,0x80000010,0);
      LOCK();
      plVar10 = plVar13 + -1;
      lVar7 = *plVar10;
      *(int *)plVar10 = (int)*plVar10 + -1;
      UNLOCK();
      if ((int)lVar7 < 2) {
        (**(code **)(*(longlong *)plVar13[-3] + 8))();
      }
      LOCK();
      plVar12 = plVar12 + -1;
      lVar7 = *plVar12;
      *(int *)plVar12 = (int)*plVar12 + -1;
      UNLOCK();
      if ((int)lVar7 < 2) {
        (**(code **)(*(longlong *)*plVar8 + 8))((longlong *)*plVar8,plVar8);
      }
      LOCK();
      piVar1 = (int *)(local_758._0_8_ - 8);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 < 2) {
        (**(code **)(**(longlong **)(local_758._0_8_ - 0x18) + 8))();
      }
      LOCK();
      plVar10 = local_790 + -1;
      lVar7 = *plVar10;
      *(int *)plVar10 = (int)*plVar10 + -1;
      UNLOCK();
      if ((int)lVar7 < 2) {
        (**(code **)(*(longlong *)local_790[-3] + 8))();
      }
      CStdioFile::Abort((CStdioFile *)&local_720);
    }
    else {
      FUN_1402d2e00(local_6e8,0,0xf8);
      FUN_140031820(local_6e8);
      local_760 = (longlong *)0x0;
      plVar8 = (longlong *)FUN_140101490();
      if (plVar8 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
        FUN_140005e10(0x80004005);
      }
      lVar7 = (**(code **)(*plVar8 + 0x18))(plVar8);
      local_760 = (longlong *)(lVar7 + 0x18);
      FUN_1400f634c(param_1 + 0x35,&local_760);
      uVar14 = FUN_140033f30(local_6d8,"VERSION\t2");
      FUN_1400341e0(uVar14);
      uVar14 = FUN_140033f30(local_6d8,"CRSID\t");
      pppppuVar20 = &local_740;
      if (0xf < local_728) {
        pppppuVar20 = local_740;
      }
      uVar14 = FUN_140035ed0(uVar14,pppppuVar20,local_730);
      FUN_1400341e0(uVar14);
      uVar14 = FUN_140033f30(local_6d8,"GROUP\t");
      LVar15 = SendMessageW((HWND)param_1[0x5a],0x147,0,0);
      switch((int)LVar15) {
      default:
        puVar18 = &DAT_140347960;
        break;
      case 1:
        puVar18 = &DAT_14034a99c;
        break;
      case 2:
        puVar18 = &DAT_14034a9a0;
        break;
      case 3:
        puVar18 = &DAT_14034a9a4;
        break;
      case 4:
        puVar18 = &DAT_14034a9a8;
        break;
      case 5:
        puVar18 = &DAT_14034a9ac;
        break;
      case 6:
        puVar18 = &DAT_14034a9b0;
      }
      uVar14 = FUN_140033f30(uVar14,puVar18);
      FUN_1400341e0(uVar14);
      local_58 = 0;
      uStack_50 = 0;
      local_48 = 0;
      local_40 = 0;
      lVar7 = -1;
      do {
        lVar7 = lVar7 + 1;
      } while (*(short *)((longlong)local_760 + lVar7 * 2) != 0);
      FUN_140003b50(&local_58);
      puVar16 = (undefined8 *)FUN_1400038d0(&local_780,&local_58);
      uVar14 = FUN_140033f30(local_6d8,"TITLE\t");
      puVar11 = puVar16 + 2;
      if (0xf < (ulonglong)puVar16[3]) {
        puVar16 = (undefined8 *)*puVar16;
      }
      uVar14 = FUN_140035ed0(uVar14,puVar16,*puVar11);
      FUN_1400341e0(uVar14);
      FUN_140003430(&local_780);
      uVar14 = FUN_140033f30(local_6d8,"LIFE\t");
      uVar17 = SendMessageW((HWND)param_1[0x26f],0x472,0,0);
      uVar14 = FUN_140031bf0(uVar14,uVar17 & 0xffffffff);
      FUN_1400341e0(uVar14);
      uVar14 = FUN_140033f30(local_6d8,"DAMAGE\t");
      LVar15 = SendMessageW((HWND)param_1[0x1dc],0x147,0,0);
      extraout_EAX = (int)LVar15;
      puVar18 = &DAT_14034a9b8;
      if (extraout_EAX == 0) {
LAB_14002f6c1:
        puVar19 = &DAT_14034a9b4;
      }
      else if (extraout_EAX == 1) {
        puVar19 = &DAT_14034a9b8;
      }
      else {
        if (extraout_EAX != 2) goto LAB_14002f6c1;
        puVar19 = &DAT_14034a9bc;
      }
      uVar14 = FUN_140033f30(uVar14,puVar19);
      uVar14 = FUN_140033f30(uVar14,&DAT_14034ac04);
      uVar17 = SendMessageW((HWND)param_1[0x28d],0x472,0,0);
      uVar14 = FUN_140031bf0(uVar14,uVar17 & 0xffffffff);
      FUN_1400341e0(uVar14);
      uVar14 = FUN_140033f30(local_6d8,"HEAL\t");
      uVar17 = SendMessageW((HWND)param_1[0x2ab],0x472,0,0);
      uVar14 = FUN_140031bf0(uVar14,uVar17 & 0xffffffff);
      FUN_1400341e0(uVar14);
      uVar14 = FUN_140033f30(local_6d8,"HEALJDG\t");
      uVar17 = SendMessageW((HWND)param_1[0x2c9],0x472,0,0);
      uVar14 = FUN_140031bf0(uVar14,uVar17 & 0xffffffff);
      uVar14 = FUN_140033f30(uVar14,&DAT_14034ac04);
      LVar15 = SendMessageW((HWND)param_1[0x1fa],0x147,0,0);
      extraout_EAX_00 = (int)LVar15;
      if (extraout_EAX_00 != 0) {
        if (extraout_EAX_00 == 1) {
          puVar18 = &DAT_14034a9bc;
        }
        else if (extraout_EAX_00 == 2) {
          puVar18 = &DAT_14034b0e0;
        }
      }
      uVar14 = FUN_140033f30(uVar14,puVar18);
      FUN_1400341e0(uVar14);
      param_1 = param_1 + 0x2fe;
      do {
        cVar3 = (char)param_1[8];
        if (cVar3 == '\0') {
          switch((int)param_1[-1]) {
          default:
            puVar18 = &DAT_14034a850;
            break;
          case 1:
            puVar18 = &DAT_14034a854;
            break;
          case 2:
            puVar18 = &DAT_14034a858;
            break;
          case 3:
            puVar18 = &DAT_14034a85c;
            break;
          case 4:
            puVar18 = &DAT_14034a864;
            break;
          case 5:
            puVar18 = &DAT_14034a860;
          }
          uVar14 = FUN_1400034a0(&local_58,param_1);
          puVar16 = (undefined8 *)FUN_1400038d0(&local_780,uVar14);
          uVar14 = FUN_140033f30(local_6d8,"TRACK\t");
          uVar14 = FUN_140031bf0(uVar14,plVar10);
          uVar14 = FUN_140033f30(uVar14,"\tCHART\t");
          puVar11 = puVar16 + 2;
          if (0xf < (ulonglong)puVar16[3]) {
            puVar16 = (undefined8 *)*puVar16;
          }
          uVar14 = FUN_140035ed0(uVar14,puVar16,*puVar11);
          uVar14 = FUN_140033f30(uVar14,&DAT_14034ac04);
          uVar14 = FUN_140033f30(uVar14,puVar18);
          FUN_1400341e0(uVar14);
          FUN_140003430(&local_780);
        }
        else if (cVar3 == '\x01') {
          if ((char)param_1[8] != '\x01') {
            FUN_1400398b0();
            goto LAB_14002feac;
          }
          uVar14 = FUN_1400034a0(&local_58);
          puVar16 = (undefined8 *)FUN_1400038d0(&local_780,uVar14);
          uVar14 = FUN_140033f30(local_6d8,"TRACK\t");
          uVar14 = FUN_140031bf0(uVar14,plVar10);
          uVar14 = FUN_140033f30(uVar14,"\tLEVEL\t");
          puVar11 = puVar16 + 2;
          if (0xf < (ulonglong)puVar16[3]) {
            puVar16 = (undefined8 *)*puVar16;
          }
          uVar14 = FUN_140035ed0(uVar14,puVar16,*puVar11);
          FUN_1400341e0(uVar14);
          FUN_140003430(&local_780);
        }
        else if (cVar3 == '\x02') {
          puVar4 = (undefined4 *)*param_1;
          for (puVar21 = (undefined4 *)param_1[-1]; puVar21 != puVar4; puVar21 = puVar21 + 0x12) {
            switch(*puVar21) {
            default:
              puVar18 = &DAT_14034a850;
              break;
            case 1:
              puVar18 = &DAT_14034a854;
              break;
            case 2:
              puVar18 = &DAT_14034a858;
              break;
            case 3:
              puVar18 = &DAT_14034a85c;
              break;
            case 4:
              puVar18 = &DAT_14034a864;
              break;
            case 5:
              puVar18 = &DAT_14034a860;
            }
            uVar14 = FUN_1400034a0(&local_58,puVar21 + 2);
            puVar16 = (undefined8 *)FUN_1400038d0(&local_780,uVar14);
            uVar14 = FUN_140033f30(local_6d8,"TRACK\t");
            uVar14 = FUN_140031bf0(uVar14,plVar10);
            uVar14 = FUN_140033f30(uVar14,"\tRANDOM\t");
            puVar11 = puVar16 + 2;
            if (0xf < (ulonglong)puVar16[3]) {
              puVar16 = (undefined8 *)*puVar16;
            }
            uVar14 = FUN_140035ed0(uVar14,puVar16,*puVar11);
            uVar14 = FUN_140033f30(uVar14,&DAT_14034ac04);
            uVar14 = FUN_140033f30(uVar14,puVar18);
            FUN_1400341e0(uVar14);
            FUN_140003430(&local_780);
          }
        }
        plVar8 = local_790;
        uVar22 = (int)plVar10 + 1;
        plVar10 = (longlong *)(ulonglong)uVar22;
        param_1 = param_1 + 10;
      } while ((int)uVar22 < 3);
      LVar15 = SendMessageW((HWND)local_790[0x2e7],0xf0,0,0);
      if ((int)LVar15 != 0) {
        uVar14 = FUN_140033f30(local_6d8,"NODUP\tTRUE");
        FUN_1400341e0(uVar14);
      }
      if ((char)plVar8[0x31b] != '\0') {
        uVar14 = FUN_140033f30(local_6d8,"REWRITE\tSPEED\t");
        uVar14 = FUN_1400319e0(uVar14,plVar8[0x31c]);
        FUN_1400341e0(uVar14);
      }
      if ((char)plVar8[0x31d] != '\0') {
        uVar14 = FUN_140033f30(local_6d8,"REWRITE\tFIELDWALL\tTRUE");
        FUN_1400341e0(uVar14);
        uVar14 = FUN_140033f30(local_6d8,"FIELDWALL\tINIT\t");
        uVar14 = FUN_1400319e0(uVar14,plVar8[0x31e]);
        FUN_1400341e0(uVar14);
        uVar14 = FUN_140033f30(local_6d8,"FIELDWALL\tFAR\t");
        uVar14 = FUN_1400319e0(uVar14,plVar8[799]);
        FUN_1400341e0(uVar14);
        uVar14 = FUN_140033f30(local_6d8,"FIELDWALL\tNEAR\t");
        uVar14 = FUN_1400319e0(uVar14,plVar8[800]);
        FUN_1400341e0(uVar14);
        uVar14 = FUN_140033f30(local_6d8,"FIELDWALL\tSTEP_S\t");
        uVar14 = FUN_1400319e0(uVar14,plVar8[0x321]);
        FUN_1400341e0(uVar14);
        uVar14 = FUN_140033f30(local_6d8,"FIELDWALL\tSTEP_F\t");
        uVar14 = FUN_1400319e0(uVar14,plVar8[0x322]);
        FUN_1400341e0(uVar14);
      }
      if ((char)plVar8[0x323] != '\0') {
        uVar14 = FUN_1400034a0(&local_58,plVar8 + 0x324);
        puVar16 = (undefined8 *)FUN_1400038d0(&local_780,uVar14);
        uVar14 = FUN_140033f30(local_6d8,"REWRITE\tSKILL\t");
        puVar11 = puVar16 + 2;
        if (0xf < (ulonglong)puVar16[3]) {
          puVar16 = (undefined8 *)*puVar16;
        }
        uVar14 = FUN_140035ed0(uVar14,puVar16,*puVar11);
        FUN_1400341e0(uVar14);
        FUN_140003430(&local_780);
      }
      if ((char)plVar8[0x328] != '\0') {
        uVar14 = FUN_140033f30(local_6d8,"HIDERECORD\tTRUE");
        FUN_1400341e0(uVar14);
      }
      uStack_50 = 0;
      local_48 = 0;
      local_40 = 0xf;
      local_58 = 0;
      local_798 = 8;
      local_758.Data1 = 0;
      local_758.Data2 = 0;
      local_758.Data3 = 0;
      local_758.Data4[0] = '\0';
      local_758.Data4[1] = '\0';
      local_758.Data4[2] = '\0';
      local_758.Data4[3] = '\0';
      local_758.Data4[4] = '\0';
      local_758.Data4[5] = '\0';
      local_758.Data4[6] = '\0';
      local_758.Data4[7] = '\0';
      local_748 = 0;
      if ((((byte)local_660 & 0x22) == 2) || (uVar17 = *local_690, uVar17 == 0)) {
        if (((local_660 & 4) == 0) && (*local_698 != 0)) {
          lVar7 = *local_6b8;
          lVar9 = (*local_680 - lVar7) + *local_698;
        }
        else {
          lVar9 = 0;
          lVar7 = 0;
        }
      }
      else {
        lVar7 = *local_6b0;
        if (uVar17 < local_668) {
          uVar17 = local_668;
        }
        lVar9 = uVar17 - lVar7;
      }
      if (lVar7 != 0) {
        FUN_140033ce0(&local_58,lVar7,lVar9);
      }
      uStack_778 = 0;
      local_770 = 0;
      local_768 = 0xf;
      local_780 = (undefined8 *****)0x0;
      local_798 = 6;
      local_758.Data1 = 0;
      local_758.Data2 = 0;
      local_758.Data3 = 0;
      local_758.Data4[0] = '\0';
      local_758.Data4[1] = '\0';
      local_758.Data4[2] = '\0';
      local_758.Data4[3] = '\0';
      local_758.Data4[4] = '\0';
      local_758.Data4[5] = '\0';
      local_758.Data4[6] = '\0';
      local_758.Data4[7] = '\0';
      local_748 = 0;
      if ((((byte)local_660 & 0x22) == 2) || (uVar17 = *local_690, uVar17 == 0)) {
        if (((local_660 & 4) == 0) && (*local_698 != 0)) {
          lVar7 = *local_6b8;
          lVar9 = (*local_680 - lVar7) + *local_698;
        }
        else {
          lVar9 = 0;
          lVar7 = 0;
        }
      }
      else {
        lVar7 = *local_6b0;
        if (uVar17 < local_668) {
          uVar17 = local_668;
        }
        lVar9 = uVar17 - lVar7;
      }
      if (lVar7 != 0) {
        FUN_140033ce0(&local_780,lVar7,lVar9);
      }
      pppppuVar20 = &local_780;
      if (0xf < local_768) {
        pppppuVar20 = local_780;
      }
      FUN_14012c8b8(&local_720,pppppuVar20,local_48 & 0xffffffff);
      FUN_140003430(&local_780);
      FUN_140003430(&local_58);
      uVar23 = FUN_14012c1c8(&local_720);
      puVar11 = (undefined8 *)FUN_1400c0ae0(uVar23,&local_790,0x180);
      FUN_140100198(*puVar11,0x40,0);
      LOCK();
      plVar10 = local_790 + -1;
      lVar7 = *plVar10;
      *(int *)plVar10 = (int)*plVar10 + -1;
      UNLOCK();
      if ((int)lVar7 < 2) {
        (**(code **)(*(longlong *)local_790[-3] + 8))();
      }
      LOCK();
      plVar10 = local_760 + -1;
      lVar7 = *plVar10;
      *(int *)plVar10 = (int)*plVar10 + -1;
      UNLOCK();
      if ((int)lVar7 < 2) {
        (**(code **)(*(longlong *)local_760[-3] + 8))();
      }
      FUN_14002ff40(local_6e8);
    }
    FUN_14012c04c(&local_720);
  }
  FUN_140003430(&local_740);
LAB_14002fe6a:
  FUN_140129d00(local_5e8);
  return;
}


=== My Course @ FUN_14002e5d0 14002e5d0

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_14002e5d0(longlong param_1)

{
  undefined4 *puVar1;
  int iVar2;
  undefined8 *puVar3;
  longlong local_res8;
  undefined4 local_88;
  undefined4 uStack_84;
  undefined4 uStack_80;
  undefined4 uStack_7c;
  undefined4 uStack_78;
  undefined4 uStack_74;
  undefined8 local_70;
  undefined8 uStack_68;
  undefined8 uStack_60;
  undefined8 uStack_58;
  undefined8 uStack_50;
  undefined8 local_48;
  ulonglong auStack_40 [4];
  ulonglong uStack_20;
  
  FUN_1400fee54(param_1 + 0x1a8,L"My Course");
  SendMessageW(*(HWND *)(param_1 + 0x2d0),0x14e,0,0);
  SendMessageW(*(HWND *)(param_1 + 0x1378),0x471,0,10);
  SendMessageW(*(HWND *)(param_1 + 0x1468),0x471,0,1);
  SendMessageW(*(HWND *)(param_1 + 0xee0),0x14e,0,0);
  SendMessageW(*(HWND *)(param_1 + 0xfd0),0x14e,0,0);
  SendMessageW(*(HWND *)(param_1 + 0x1558),0x471,0,0);
  SendMessageW(*(HWND *)(param_1 + 0x1648),0x471,0,0);
  puVar3 = (undefined8 *)(param_1 + 0x678);
  iVar2 = 0;
  do {
    auStack_40[0] = 0;
    uStack_50 = 0;
    uStack_84 = 0;
    local_48 = 0;
    local_88 = 0;
    local_70 = 0;
    uStack_80 = 0;
    uStack_7c = 0;
    uStack_78 = 0;
    uStack_74 = 0;
    uStack_68 = 0;
    uStack_60 = 0;
    uStack_58 = 0;
    FUN_140003b50(&uStack_80,&DAT_14034796c,0);
    uStack_58 = 0;
    uStack_50 = 0;
    local_48 = 7;
    uStack_60 = 0;
    auStack_40[0] = auStack_40[0] & 0xffffffffffffff00;
    local_res8 = (longlong)iVar2 * 0x50 + 0x17e8 + param_1;
    FUN_140036810(1,&local_res8);
    if ((char)auStack_40[0] != -1) {
      if ((char)auStack_40[0] == '\0') {
        FUN_140002a40(&uStack_60);
        puVar1 = &uStack_80;
      }
      else {
        puVar1 = &local_88;
        if ((char)auStack_40[0] != '\x01') {
          FUN_1400330d0();
          goto LAB_14002e779;
        }
      }
      FUN_140002a40(puVar1);
    }
LAB_14002e779:
    SendMessageW((HWND)*puVar3,0x14e,0,0);
    iVar2 = iVar2 + 1;
    puVar3 = puVar3 + 0x1e;
    if (2 < iVar2) {
      uStack_74 = 0;
      uStack_78 = 0;
      local_48 = 0;
      local_88 = 0;
      uStack_84 = 0;
      auStack_40[2] = 0;
      uStack_20 = 0;
      auStack_40[3] = 0;
      uStack_80 = (undefined4)DAT_140398678;
      uStack_7c = (undefined4)((ulonglong)DAT_140398678 >> 0x20);
      uStack_68 = _DAT_140398960;
      uStack_60 = _UNK_140398968;
      local_70 = 0;
      auStack_40[0] = 0;
      auStack_40[1] = 0;
      uStack_58 = _DAT_140398940;
      uStack_50 = _UNK_140398948;
      FUN_140003b50(auStack_40,L"None",4);
      *(undefined1 *)(param_1 + 0x18d8) = (undefined1)local_88;
      *(ulonglong *)(param_1 + 0x18e0) = CONCAT44(uStack_7c,uStack_80);
      *(undefined1 *)(param_1 + 0x18e8) = (undefined1)uStack_78;
      *(undefined8 *)(param_1 + 0x18f0) = local_70;
      *(undefined8 *)(param_1 + 0x18f8) = uStack_68;
      uStack_20 = uStack_20 & 0xffffffffffffff00;
      *(undefined8 *)(param_1 + 0x1910) = uStack_50;
      *(undefined8 *)(param_1 + 0x1900) = uStack_60;
      *(undefined8 *)(param_1 + 0x1908) = uStack_58;
      *(undefined1 *)(param_1 + 0x1918) = (undefined1)local_48;
      FUN_140003010(param_1 + 0x1920,auStack_40);
      *(undefined1 *)(param_1 + 0x1940) = (undefined1)uStack_20;
      FUN_140002a40(auStack_40);
      FUN_14002e8b0(param_1);
      return;
    }
  } while( true );
}


=== Hard2Air @ FUN_14002d6b0 14002d6b0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_14002d6b0(longlong param_1)

{
  undefined8 uVar1;
  undefined8 *lParam;
  undefined1 auStack_d8 [32];
  undefined1 local_b8 [16];
  undefined1 local_a8 [128];
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_d8;
  FUN_1400ffcbc();
  if (*(char *)(param_1 + 400) != '\0') {
    FUN_14008f360(*(undefined8 *)(param_1 + 0x198));
  }
  FUN_14008e200(param_1);
  SendMessageW(*(HWND *)(param_1 + 0x1f0),0xf1,(ulonglong)**(byte **)(param_1 + 0x1a8),0);
  uVar1 = *(undefined8 *)(*(longlong *)(param_1 + 0x1a8) + 8);
  FUN_140035e60(local_b8,0xffffffffffffffff,L"%%.%df",1);
  FUN_1400345c0(local_a8,0xffffffffffffffff,local_b8,(int)uVar1);
  FUN_1400fee54(param_1 + 0x2a0,local_a8);
  SendMessageW(*(HWND *)(param_1 + 0x3c8),0xf1,
               (ulonglong)*(byte *)(*(longlong *)(param_1 + 0x1a8) + 0x10),0);
  uVar1 = *(undefined8 *)(*(longlong *)(param_1 + 0x1a8) + 0x18);
  FUN_140035e60(local_b8,0xffffffffffffffff,L"%%.%df",1);
  FUN_1400345c0(local_a8,0xffffffffffffffff,local_b8,(int)uVar1);
  FUN_1400fee54(param_1 + 0x478,local_a8);
  uVar1 = *(undefined8 *)(*(longlong *)(param_1 + 0x1a8) + 0x20);
  FUN_140035e60(local_b8,0xffffffffffffffff,L"%%.%df",1);
  FUN_1400345c0(local_a8,0xffffffffffffffff,local_b8,(int)uVar1);
  FUN_1400fee54(param_1 + 0x648,local_a8);
  uVar1 = *(undefined8 *)(*(longlong *)(param_1 + 0x1a8) + 0x28);
  FUN_140035e60(local_b8,0xffffffffffffffff,L"%%.%df",1);
  FUN_1400345c0(local_a8,0xffffffffffffffff,local_b8,(int)uVar1);
  FUN_1400fee54(param_1 + 0x560,local_a8);
  uVar1 = *(undefined8 *)(*(longlong *)(param_1 + 0x1a8) + 0x30);
  FUN_140035e60(local_b8,0xffffffffffffffff,L"%%.%df",1);
  FUN_1400345c0(local_a8,0xffffffffffffffff,local_b8,(int)uVar1);
  FUN_1400fee54(param_1 + 0x730,local_a8);
  uVar1 = *(undefined8 *)(*(longlong *)(param_1 + 0x1a8) + 0x38);
  FUN_140035e60(local_b8,0xffffffffffffffff,L"%%.%df",1);
  FUN_1400345c0(local_a8,0xffffffffffffffff,local_b8,(int)uVar1);
  FUN_1400fee54(param_1 + 0x818,local_a8);
  SendMessageW(*(HWND *)(param_1 + 0x940),0xf1,
               (ulonglong)*(byte *)(*(longlong *)(param_1 + 0x1a8) + 0x40),0);
  SendMessageW(*(HWND *)(param_1 + 0xa30),0x143,0,0x14034a8e8);
  SendMessageW(*(HWND *)(param_1 + 0xa30),0x143,0,0x14034a8f8);
  SendMessageW(*(HWND *)(param_1 + 0xa30),0x143,0,0x14034a908);
  SendMessageW(*(HWND *)(param_1 + 0xa30),0x143,0,0x14034a918);
  SendMessageW(*(HWND *)(param_1 + 0xa30),0x143,0,0x14034a928);
  SendMessageW(*(HWND *)(param_1 + 0xa30),0x143,0,0x14034a940);
  lParam = (undefined8 *)(*(longlong *)(param_1 + 0x1a8) + 0x48);
  if (7 < *(ulonglong *)(*(longlong *)(param_1 + 0x1a8) + 0x60)) {
    lParam = (undefined8 *)*lParam;
  }
  SendMessageW(*(HWND *)(param_1 + 0xa30),0x14d,0xffffffffffffffff,(LPARAM)lParam);
  SendMessageW(*(HWND *)(param_1 + 0xb20),0xf1,
               (ulonglong)*(byte *)(*(longlong *)(param_1 + 0x1a8) + 0x68),0);
  return 1;
}


