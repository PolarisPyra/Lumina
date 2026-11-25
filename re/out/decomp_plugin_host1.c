=== FUN_1400bf290 1400bf290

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


=== FUN_1400bef80 1400bef80

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400bef80(longlong param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  undefined1 auStack_6a8 [40];
  undefined ***local_680;
  undefined **local_678 [40];
  undefined **local_538 [3];
  undefined1 local_520 [24];
  undefined1 local_508;
  undefined8 local_500;
  undefined8 local_4f8;
  undefined8 uStack_4f0;
  undefined1 local_4e8;
  undefined8 local_4e0;
  longlong *local_4d8;
  undefined **local_4d0 [29];
  undefined **local_3e8 [29];
  undefined8 local_300;
  undefined **local_2f8 [29];
  undefined **local_210 [29];
  undefined **local_128 [30];
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_6a8;
  FUN_1402d2e00(local_678,0,0x638);
  FUN_140102524(local_678,0x23a,*(undefined8 *)(param_1 + 0x40));
  local_508 = 1;
  local_500 = 0;
  local_4f8 = 0;
  uStack_4f0 = 0;
  local_4e8 = 1;
  local_4e0 = 0;
  local_4d8 = (longlong *)0x0;
  local_678[0] = CDialogManagePlugins::vftable;
  local_680 = local_4d0;
  CWnd::CWnd((CWnd *)local_4d0);
  local_4d0[0] = CDarkListCtrl::vftable;
  CWnd::CWnd((CWnd *)local_3e8);
  local_3e8[0] = CDarkHeaderCtrl::vftable;
  local_300 = 0xffffffffffffffff;
  CWnd::CWnd((CWnd *)local_2f8);
  local_2f8[0] = CDarkEdit::vftable;
  CWnd::CWnd((CWnd *)local_210);
  local_210[0] = CDarkEdit::vftable;
  CWnd::CWnd((CWnd *)local_128);
  local_128[0] = CDarkEdit::vftable;
  lVar5 = FUN_1400ff748(local_678);
  if (lVar5 == 1) {
    FUN_1400ee160(param_1 + 0x408);
  }
  local_678[0] = CDialogManagePlugins::vftable;
  local_128[0] = CDarkEdit::vftable;
  FUN_140128dac(local_128);
  local_210[0] = CDarkEdit::vftable;
  FUN_140128dac(local_210);
  local_2f8[0] = CDarkEdit::vftable;
  FUN_140128dac(local_2f8);
  local_4d0[0] = CDarkListCtrl::vftable;
  local_3e8[0] = CDarkHeaderCtrl::vftable;
  FUN_140102c58(local_3e8);
  FUN_140102cc4(local_4d0);
  plVar4 = local_4d8;
  if (local_4d8 != (longlong *)0x0) {
    LOCK();
    plVar1 = local_4d8 + 1;
    lVar5 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*local_4d8)(local_4d8);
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
  FUN_1400053a0(&local_500);
  FUN_1401019cc(local_520);
  local_538[0] = CBrush::vftable;
  FUN_140006010(local_538);
  FUN_1400fefd0(local_678);
  return;
}


=== FUN_1400bcd00 1400bcd00

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined * FUN_1400bcd00(void)

{
  int iVar1;
  
  FUN_140168c88(&DAT_140406500,1);
  _DAT_140406500 = CMargreteApp::vftable;
  DAT_1404066c8 = 0x8019;
  DAT_1404066cc = 0x8016;
  _DAT_1404066d0 = 0xf0;
  _DAT_1404066d8 = 1;
  _DAT_1404066dc = 0;
  DAT_1404066e0 = 10;
  FUN_1400bd0d0(&DAT_1404066e8);
  FUN_1400bd0d0(&DAT_140406748);
  _DAT_1404067a8 = 0x101010101010101;
  _DAT_1404067b0 = 0x1010101;
  _DAT_1404067b4 = 0x101;
  DAT_1404067b8 = 0;
  DAT_1404067c0 = 0;
  DAT_1404067c8 = 0;
  _DAT_1404067d0 = 0xfffffff9;
  _DAT_1404067d8 = 0;
  _DAT_1404067e0 = 0;
  _DAT_1404067e8 = 0;
  _DAT_1404067f0 = 0;
  DAT_1404067f8 = 0;
  DAT_140406800 = 0;
  uRam0000000140406808 = 0;
  _DAT_140406810 = 0;
  DAT_140406818 = 0;
  _DAT_140406820 = 0;
  _DAT_140406828 = 0;
  _DAT_14040682c = 0x3f800000;
  DAT_140406830 = 0;
  DAT_140406838 = 0;
  DAT_140406840 = 0;
  uRam0000000140406848 = 0;
  DAT_140406850 = 0;
  uRam0000000140406860 = 0;
  _DAT_140406868 = 0;
  DAT_140406870 = 7;
  DAT_140406858 = 0;
  DAT_140406878 = 0;
  iVar1 = BASS_Init(0xffffffff,0xac44,2,0,0);
  _DAT_1404067e8 = CONCAT11(DAT_1404067e9,iVar1 != 0);
  if (DAT_140406878 != 0) {
    timeKillEvent(DAT_140406878);
  }
  if (DAT_140406761 != '\0') {
    timeBeginPeriod(1);
  }
  uRam0000000140406888 = 0;
  DAT_140406890 = 0;
  DAT_140406898 = 7;
  DAT_140406880 = 0;
  uRam00000001404068a8 = 0;
  _DAT_1404068b0 = 0;
  _DAT_1404068b8 = 7;
  _DAT_1404068a0 = 0;
  uRam00000001404068c8 = 0;
  DAT_1404068d0 = 0;
  DAT_1404068d8 = 7;
  DAT_1404068c0 = 0;
  DAT_1404068e0 = 0;
  _DAT_1404068e8 = CMenu::vftable;
  DAT_1404068f0 = 0;
  DAT_1404068f8 = 0;
  DAT_140406900 = 0;
  DAT_1404068f8 = FUN_1400f3188(0x98);
  *(longlong *)DAT_1404068f8 = DAT_1404068f8;
  *(longlong *)(DAT_1404068f8 + 8) = DAT_1404068f8;
  *(longlong *)(DAT_1404068f8 + 0x10) = DAT_1404068f8;
  *(undefined2 *)(DAT_1404068f8 + 0x18) = 0x101;
  DAT_140406908 = 0;
  DAT_140406910 = 0;
  uRam0000000140406918 = 0;
  _DAT_140406938 = 0;
  uRam0000000140406940 = 0;
  _DAT_140406948 = 0;
  uRam0000000140406950 = 0;
  _DAT_140406958 = 0;
  uRam0000000140406960 = 0;
  _DAT_140406928 = 0;
  _DAT_140406930 = 0;
  _DAT_140406968 = 0xffffffff;
  _DAT_140406920 = 2;
  DAT_14040696c = 0;
  DAT_140406970 = 0;
  DAT_140406978 = 0;
  DAT_140406970 = FUN_1400f3188(0x40);
  *(longlong *)DAT_140406970 = DAT_140406970;
  *(longlong *)(DAT_140406970 + 8) = DAT_140406970;
  _DAT_140406980 = 0;
  DAT_140406988 = 0;
  _DAT_140406990 = 0;
  DAT_140406988 = FUN_1400f3188(0x70);
  *(longlong *)DAT_140406988 = DAT_140406988;
  *(longlong *)(DAT_140406988 + 8) = DAT_140406988;
  _DAT_140406998 = 0;
  _DAT_1404069a0 = 0;
  uRam00000001404069a8 = 0;
  _DAT_1404069b0 = 7;
  _DAT_1404069b8 = 8;
  _DAT_140406980 = 0x3f800000;
  FUN_1400b3380(&DAT_140406998,0x10,DAT_140406988);
  _DAT_1404069c0 = 1;
  _DAT_1404069c8 = 0;
  _DAT_1404069d0 = 0;
  _DAT_1404069d8 = 0;
  _DAT_1404069e0 = 0;
  _DAT_1404069e8 = 0;
  _DAT_1404069e0 = FUN_1400f3188(0x30);
  *(longlong *)_DAT_1404069e0 = _DAT_1404069e0;
  *(longlong *)(_DAT_1404069e0 + 8) = _DAT_1404069e0;
  *(longlong *)(_DAT_1404069e0 + 0x10) = _DAT_1404069e0;
  *(undefined2 *)(_DAT_1404069e0 + 0x18) = 0x101;
  DAT_1404069f0 = 0;
  DAT_1404069f8 = 0;
  DAT_1404069f0 = FUN_1400f3188(0x48);
  *(longlong *)DAT_1404069f0 = DAT_1404069f0;
  *(longlong *)(DAT_1404069f0 + 8) = DAT_1404069f0;
  *(longlong *)(DAT_1404069f0 + 0x10) = DAT_1404069f0;
  *(undefined2 *)(DAT_1404069f0 + 0x18) = 0x101;
  FUN_14016be54(&DAT_140406500,L"inonote.margrete.1.0.0.0");
  _DAT_14040664c = 0x3f;
  return &DAT_140406500;
}


=== FUN_1400eac00 1400eac00

void FUN_1400eac00(undefined8 param_1,longlong *param_2)

{
  ushort uVar1;
  undefined8 *puVar2;
  undefined8 *puVar3;
  int iVar4;
  ushort *puVar5;
  longlong lVar6;
  longlong lVar7;
  int iVar8;
  undefined8 *puVar9;
  bool bVar10;
  
  (**(code **)*param_2)(param_2,1);
  puVar3 = DAT_140406988;
  iVar8 = 0x1f72;
  puVar2 = (undefined8 *)*DAT_140406988;
  do {
    if (puVar2 == puVar3) {
      return;
    }
    if (iVar8 == (int)param_2[1]) {
      puVar9 = puVar2 + 6;
      lVar7 = -1;
      puVar5 = (ushort *)&DAT_1404068c0;
      if (7 < DAT_1404068d8) {
        puVar5 = DAT_1404068c0;
      }
      do {
        lVar7 = lVar7 + 1;
      } while (puVar5[lVar7] != 0);
      lVar6 = puVar2[8];
      if (7 < (ulonglong)puVar2[9]) {
        puVar9 = (undefined8 *)*puVar9;
      }
      if (lVar6 == lVar7) {
        if (lVar6 == 0) {
          bVar10 = true;
        }
        else {
          lVar7 = (longlong)puVar9 - (longlong)puVar5;
          do {
            uVar1 = *(ushort *)(lVar7 + (longlong)puVar5);
            if (uVar1 != *puVar5) {
              iVar4 = 1;
              if (uVar1 < *puVar5) {
                iVar4 = -1;
              }
              goto LAB_1400eacc6;
            }
            puVar5 = puVar5 + 1;
            lVar6 = lVar6 + -1;
          } while (lVar6 != 0);
          iVar4 = 0;
LAB_1400eacc6:
          bVar10 = iVar4 == 0;
        }
      }
      else {
        bVar10 = false;
      }
      (**(code **)(*param_2 + 0x10))(param_2,bVar10);
    }
    puVar2 = (undefined8 *)*puVar2;
    iVar8 = iVar8 + 1;
  } while( true );
}


=== FUN_1400eaea0 1400eaea0

undefined8 FUN_1400eaea0(undefined8 param_1,int param_2)

{
  undefined8 *puVar1;
  short *psVar2;
  longlong lVar3;
  int iVar4;
  undefined8 *puVar5;
  longlong lVar6;
  short *psVar7;
  
  iVar4 = 0x1f72;
  puVar1 = (undefined8 *)*DAT_140406988;
  while( true ) {
    if (puVar1 == DAT_140406988) {
      return 0;
    }
    if (iVar4 == param_2) break;
    puVar1 = (undefined8 *)*puVar1;
    iVar4 = iVar4 + 1;
  }
  psVar7 = (short *)(puVar1 + 6);
  psVar2 = psVar7;
  if (7 < (ulonglong)puVar1[9]) {
    psVar2 = *(short **)psVar7;
  }
  puVar5 = &DAT_1404068c0;
  if (7 < DAT_1404068d8) {
    puVar5 = DAT_1404068c0;
  }
  if (DAT_1404068d0 != puVar1[8]) {
LAB_1400eaf45:
    if ((undefined8 **)psVar7 != &DAT_1404068c0) {
      if (7 < (ulonglong)puVar1[9]) {
        psVar7 = *(short **)psVar7;
      }
      FUN_14000cf80(&DAT_1404068c0,psVar7,puVar1[8]);
    }
    FUN_1400bf1c0(&DAT_140406500);
    FUN_140100198(L"Changed the display language.\nRestart this app for the changes to take effect",
                  0x80000040,0);
    return 1;
  }
  if (DAT_1404068d0 != 0) {
    lVar6 = (longlong)puVar5 - (longlong)psVar2;
    lVar3 = DAT_1404068d0;
    do {
      if (*(short *)(lVar6 + (longlong)psVar2) != *psVar2) goto LAB_1400eaf45;
      psVar2 = psVar2 + 1;
      lVar3 = lVar3 + -1;
    } while (lVar3 != 0);
  }
  return 1;
}


