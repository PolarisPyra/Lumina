=== FUN_1400e8ad0 1400e8ad0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Removing unreachable block (ram,0x0001400e91f2) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 FUN_1400e8ad0(longlong param_1)

{
  code *pcVar1;
  int iVar2;
  undefined4 uVar3;
  undefined8 *puVar4;
  longlong *plVar5;
  undefined8 uVar6;
  longlong *plVar7;
  longlong lVar8;
  longlong ***ppplVar9;
  int *piVar10;
  float fVar11;
  undefined8 extraout_XMM0_Qa;
  undefined8 extraout_XMM0_Qa_00;
  undefined8 extraout_XMM0_Qa_01;
  undefined8 extraout_XMM0_Qa_02;
  undefined1 auStack_c8 [32];
  longlong ***local_a8;
  undefined4 local_a0;
  undefined4 local_98;
  undefined4 local_90;
  longlong *local_88 [2];
  longlong ***local_78;
  undefined8 uStack_70;
  ulonglong local_60;
  undefined1 local_58 [32];
  longlong local_38;
  ulonglong local_30;
  
  local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_c8;
  local_38 = 0;
  FUN_1400c0ae0(param_1,&local_38,0x7d);
  plVar5 = (longlong *)(param_1 + 0x1ab0);
  local_78 = _DAT_140398910;
  uStack_70 = _UNK_140398918;
  local_a0 = 0x80;
  local_a8 = (longlong ***)&local_78;
  iVar2 = (**(code **)(*plVar5 + 0x648))(plVar5,param_1,0x800,0x50402834);
  if (iVar2 != 0) {
    local_90 = 0;
    local_98 = 0;
    local_a0 = 0;
    local_a8 = (longlong ***)((ulonglong)local_a8 & 0xffffffff00000000);
    iVar2 = (**(code **)(*plVar5 + 0x660))(plVar5,0x80,0,0);
    if (iVar2 != 0) {
      puVar4 = (undefined8 *)FUN_1400c0ae0(extraout_XMM0_Qa,local_88,0x7c);
      FUN_1400fee54(plVar5,*puVar4);
      LOCK();
      plVar7 = local_88[0] + -1;
      lVar8 = *plVar7;
      *(int *)plVar7 = (int)*plVar7 + -1;
      UNLOCK();
      if ((int)lVar8 < 2) {
        (**(code **)(*(longlong *)local_88[0][-3] + 8))();
      }
      local_a8._0_4_ = 1;
      FUN_14010a8c0(plVar5,1,0x7e,&local_38);
      (**(code **)(*plVar5 + 0x3d8))(plVar5,0xf000);
      plVar5 = (longlong *)FUN_1400f3188(0x150);
      local_88[0] = plVar5;
      if (plVar5 == (longlong *)0x0) {
        plVar5 = (longlong *)0x0;
      }
      else {
        FUN_1402d2e00(plVar5,0,0x150);
        fVar11 = *(float *)(param_1 + 0x9ec8) * DAT_1403987b8;
        uVar6 = FUN_140146af8();
        uVar3 = FUN_140146ac4(uVar6,0x802d,0);
        local_a8._0_4_ = (int)fVar11;
        FUN_14012fb44(plVar5,0x802d,uVar3,3);
        *plVar5 = (longlong)CMargreteToolbarComboBoxButtonEx::vftable;
      }
      *(longlong **)(param_1 + 0x8b48) = plVar5;
      piVar10 = &DAT_1403f2698;
      do {
        iVar2 = *piVar10;
        plVar5 = *(longlong **)(param_1 + 0x8b48);
        pcVar1 = *(code **)(*plVar5 + 0x198);
        FUN_140005450(&local_78,0x780 / (longlong)iVar2 & 0xffffffff);
        ppplVar9 = (longlong ***)&local_78;
        if (7 < local_60) {
          ppplVar9 = local_78;
        }
        puVar4 = (undefined8 *)FUN_1400c0c00(&DAT_140406500,local_88,0x15a,ppplVar9);
        (*pcVar1)(plVar5,*puVar4,(longlong)iVar2);
        LOCK();
        plVar5 = local_88[0] + -1;
        lVar8 = *plVar5;
        *(int *)plVar5 = (int)*plVar5 + -1;
        UNLOCK();
        if ((int)lVar8 < 2) {
          (**(code **)(*(longlong *)local_88[0][-3] + 8))();
        }
        uVar6 = FUN_140002a40(&local_78);
        piVar10 = piVar10 + 1;
      } while (piVar10 != &DAT_1403f26d4);
      plVar5 = *(longlong **)(param_1 + 0x8b48);
      pcVar1 = *(code **)(*plVar5 + 0x198);
      puVar4 = (undefined8 *)FUN_1400c0ae0(uVar6,local_88,0x159);
      (*pcVar1)(plVar5,*puVar4,0);
      LOCK();
      plVar5 = local_88[0] + -1;
      lVar8 = *plVar5;
      *(int *)plVar5 = (int)*plVar5 + -1;
      UNLOCK();
      if ((int)lVar8 < 2) {
        (**(code **)(*(longlong *)local_88[0][-3] + 8))();
      }
      plVar5 = (longlong *)FUN_1400f3188(0x150);
      local_88[0] = plVar5;
      if (plVar5 == (longlong *)0x0) {
        plVar5 = (longlong *)0x0;
      }
      else {
        FUN_1402d2e00(plVar5,0,0x150);
        fVar11 = *(float *)(param_1 + 0x9ec8) * DAT_1403987b8;
        uVar6 = FUN_140146af8();
        uVar3 = FUN_140146ac4(uVar6,0x802e,0);
        local_a8._0_4_ = (int)fVar11;
        FUN_14012fb44(plVar5,0x802e,uVar3,3);
        *plVar5 = (longlong)CMargreteToolbarComboBoxButtonEx::vftable;
      }
      *(longlong **)(param_1 + 0x8b50) = plVar5;
      iVar2 = 0;
      lVar8 = 0;
      do {
        plVar5 = *(longlong **)(param_1 + 0x8b50);
        pcVar1 = *(code **)(*plVar5 + 0x198);
        FUN_140005450(&local_78,iVar2);
        puVar4 = (undefined8 *)FUN_140007b30(local_58,L"TIL ",&local_78);
        if (7 < (ulonglong)puVar4[3]) {
          puVar4 = (undefined8 *)*puVar4;
        }
        (*pcVar1)(plVar5,puVar4,lVar8);
        FUN_140002a40(local_58);
        FUN_140002a40(&local_78);
        iVar2 = iVar2 + 1;
        lVar8 = lVar8 + 1;
      } while (iVar2 < 0x10);
      plVar5 = (longlong *)(param_1 + 0x2e00);
      local_78 = _DAT_140398910;
      uStack_70 = _UNK_140398918;
      local_a0 = 0x7f;
      local_a8 = (longlong ***)&local_78;
      iVar2 = (**(code **)(*plVar5 + 0x648))(plVar5,param_1,0x800,0x50402834);
      if (iVar2 != 0) {
        local_90 = 0;
        local_98 = 0;
        local_a0 = 0;
        local_a8 = (longlong ***)((ulonglong)local_a8 & 0xffffffff00000000);
        iVar2 = (**(code **)(*plVar5 + 0x660))(plVar5,0x7f,0,0);
        if (iVar2 != 0) {
          puVar4 = (undefined8 *)FUN_1400c0ae0(extraout_XMM0_Qa_00,local_88,0x7f);
          FUN_1400fee54(plVar5,*puVar4);
          LOCK();
          plVar7 = local_88[0] + -1;
          lVar8 = *plVar7;
          *(int *)plVar7 = (int)*plVar7 + -1;
          UNLOCK();
          if ((int)lVar8 < 2) {
            (**(code **)(*(longlong *)local_88[0][-3] + 8))();
          }
          local_a8 = (longlong ***)CONCAT44(local_a8._4_4_,1);
          FUN_14010a8c0(plVar5,1,0x7e,&local_38);
          (**(code **)(*plVar5 + 0x3d8))(plVar5,0xf000);
          plVar5 = (longlong *)(param_1 + 0x4150);
          local_78 = _DAT_140398910;
          uStack_70 = _UNK_140398918;
          local_a0 = 0x138;
          local_a8 = (longlong ***)&local_78;
          iVar2 = (**(code **)(*plVar5 + 0x648))(plVar5,param_1,0x800,0x50402834);
          if (iVar2 != 0) {
            local_90 = 0;
            local_98 = 0;
            local_a0 = 0;
            local_a8 = (longlong ***)((ulonglong)local_a8 & 0xffffffff00000000);
            iVar2 = (**(code **)(*plVar5 + 0x660))(plVar5,0x138,0,0);
            if (iVar2 != 0) {
              puVar4 = (undefined8 *)FUN_1400c0ae0(extraout_XMM0_Qa_01,local_88,0x138);
              FUN_1400fee54(plVar5,*puVar4);
              LOCK();
              plVar7 = local_88[0] + -1;
              lVar8 = *plVar7;
              *(int *)plVar7 = (int)*plVar7 + -1;
              UNLOCK();
              if ((int)lVar8 < 2) {
                (**(code **)(*(longlong *)local_88[0][-3] + 8))();
              }
              local_a8._0_4_ = 1;
              FUN_14010a8c0(plVar5,1,0x7e,&local_38);
              (**(code **)(*plVar5 + 0x3d8))(plVar5,0xf000);
              plVar5 = (longlong *)FUN_1400f3188(200);
              local_88[0] = plVar5;
              if (plVar5 == (longlong *)0x0) {
                plVar5 = (longlong *)0x0;
              }
              else {
                FUN_1402d2e00(plVar5,0,200);
                fVar11 = *(float *)(param_1 + 0x9ec8) * DAT_1403987cc;
                uVar6 = FUN_140146af8();
                uVar3 = FUN_140146ac4(uVar6,0x80fd,0);
                local_a0 = 0;
                local_a8._0_4_ = 0;
                FUN_14013479c(plVar5,0x80fd,uVar3,0);
                *plVar5 = (longlong)CMargreteToolbarSliderButton::vftable;
                plVar7 = (longlong *)FUN_140101490();
                if (plVar7 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
                  FUN_140005e10(0x80004005);
                }
                lVar8 = (**(code **)(*plVar7 + 0x18))(plVar7);
                plVar5[0x15] = lVar8 + 0x18;
                *(undefined1 *)((longlong)plVar5 + 0xba) = 1;
                *(undefined8 *)((longlong)plVar5 + 0x94) = 100;
                *(undefined8 *)((longlong)plVar5 + 0x8c) = 0x101;
                *(undefined4 *)((longlong)plVar5 + 0x9c) = 0;
                *(undefined4 *)(plVar5 + 0x14) = 2;
                *(undefined4 *)((longlong)plVar5 + 0xa4) = 1;
                *(int *)(plVar5 + 0x11) = (int)fVar11;
                FUN_140005a10(plVar5 + 0x15,&DAT_14034d018,2);
                *(undefined4 *)(plVar5 + 0x16) = 0x3f800000;
                *(undefined2 *)(plVar5 + 0x17) = 0x100;
                plVar5[0x18] = 0;
              }
              *(longlong **)(param_1 + 0x8b58) = plVar5;
              (**(code **)(*plVar5 + 0x1a0))(plVar5,0x32,0x96);
              (**(code **)(**(longlong **)(param_1 + 0x8b58) + 0x198))
                        (*(longlong **)(param_1 + 0x8b58),100);
              (**(code **)(**(longlong **)(param_1 + 0x8b58) + 0x1b8))
                        (*(longlong **)(param_1 + 0x8b58),0x19);
              (**(code **)(**(longlong **)(param_1 + 0x8b58) + 0x1c0))
                        (*(longlong **)(param_1 + 0x8b58),10);
              plVar5 = *(longlong **)(param_1 + 0x8b58);
              pcVar1 = *(code **)(*plVar5 + 0x208);
              local_78 = (longlong ***)local_88;
              plVar7 = (longlong *)FUN_140101490();
              if (plVar7 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
                FUN_140005e10(0x80004005);
              }
              lVar8 = (**(code **)(*plVar7 + 0x18))(plVar7);
              local_88[0] = (longlong *)(lVar8 + 0x18);
              FUN_140005a10(local_88,L"Playback Rate: x%.2f",0x14);
              (*pcVar1)(plVar5,local_88,DAT_1403985dc);
              plVar5 = (longlong *)(param_1 + 0x54a0);
              local_78 = _DAT_140398910;
              uStack_70 = _UNK_140398918;
              local_a0 = 0x21b;
              local_a8 = (longlong ***)&local_78;
              iVar2 = (**(code **)(*plVar5 + 0x648))(plVar5,param_1,0x800,0x50402834);
              if (iVar2 != 0) {
                local_90 = 0;
                local_98 = 0;
                local_a0 = 0;
                local_a8 = (longlong ***)((ulonglong)local_a8 & 0xffffffff00000000);
                iVar2 = (**(code **)(*plVar5 + 0x660))(plVar5,0x21b,0,0);
                if (iVar2 != 0) {
                  puVar4 = (undefined8 *)FUN_1400c0ae0(extraout_XMM0_Qa_02,local_88,0x221);
                  FUN_1400fee54(plVar5,*puVar4);
                  LOCK();
                  plVar7 = local_88[0] + -1;
                  lVar8 = *plVar7;
                  *(int *)plVar7 = (int)*plVar7 + -1;
                  UNLOCK();
                  if ((int)lVar8 < 2) {
                    (**(code **)(*(longlong *)local_88[0][-3] + 8))();
                  }
                  local_a8 = (longlong ***)CONCAT44(local_a8._4_4_,1);
                  FUN_14010a8c0(plVar5,1,0x7e,&local_38);
                  (**(code **)(*plVar5 + 0x3d8))(plVar5,0xf000);
                  uVar6 = 1;
                  goto LAB_1400e9300;
                }
              }
            }
          }
        }
      }
    }
  }
  uVar6 = 0;
LAB_1400e9300:
  LOCK();
  piVar10 = (int *)(local_38 + -8);
  iVar2 = *piVar10;
  *piVar10 = *piVar10 + -1;
  UNLOCK();
  if (iVar2 < 2) {
    (**(code **)(**(longlong **)(local_38 + -0x18) + 8))();
  }
  return uVar6;
}


=== FUN_1400e9fc0 1400e9fc0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400e9fc0(void)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong *plVar4;
  __uint64 _Var5;
  longlong lVar6;
  undefined1 auStack_3d8 [48];
  undefined **local_3a8 [40];
  undefined **local_268 [3];
  undefined1 local_250 [24];
  undefined1 local_238;
  undefined8 local_230;
  undefined8 local_228;
  undefined8 uStack_220;
  undefined1 local_218;
  undefined8 local_210;
  longlong *local_208;
  int local_200;
  int local_1fc;
  undefined **local_1f8 [29];
  undefined1 local_110;
  undefined **local_108 [29];
  undefined1 local_20;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_3d8;
  _Var5 = CMFCToolBarComboBoxButton::GetItemDataAll(0x802d,-1);
  if (_Var5 == 0) {
    FUN_1402d2e00(local_3a8,0,0x390);
    FUN_140102524(local_3a8,0x13f,0);
    local_238 = 1;
    local_230 = 0;
    local_228 = 0;
    uStack_220 = 0;
    local_218 = 1;
    local_210 = 0;
    local_208 = (longlong *)0x0;
    local_3a8[0] = CDialogCustomSnapTick::vftable;
    local_200 = 1;
    local_1fc = 4;
    CWnd::CWnd((CWnd *)local_1f8);
    local_1f8[0] = CDarkComboBox::vftable;
    local_110 = 0;
    CWnd::CWnd((CWnd *)local_108);
    local_108[0] = CDarkComboBox::vftable;
    local_20 = 0;
    lVar6 = FUN_1400ff748(local_3a8);
    if (lVar6 == 1) {
      DAT_1404066d0 = (local_200 * 0x780) / local_1fc;
    }
    CMFCToolBarComboBoxButton::SelectItemAll(0x802d,(longlong)DAT_1404066d0);
    local_3a8[0] = CDialogCustomSnapTick::vftable;
    local_108[0] = CDarkComboBox::vftable;
    FUN_140128d84(local_108);
    local_1f8[0] = CDarkComboBox::vftable;
    FUN_140128d84(local_1f8);
    plVar4 = local_208;
    if (local_208 != (longlong *)0x0) {
      LOCK();
      plVar1 = local_208 + 1;
      lVar6 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*local_208)(local_208);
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
    FUN_1400053a0(&local_230);
    FUN_1401019cc(local_250);
    local_268[0] = CBrush::vftable;
    FUN_140006010(local_268);
    FUN_1400fefd0(local_3a8);
  }
  else {
    DAT_1404066d0 = (int)_Var5;
  }
  return;
}


=== FUN_1400ea1c0 1400ea1c0

void FUN_1400ea1c0(longlong *param_1)

{
  __uint64 _Var1;
  undefined8 uVar2;
  
  _Var1 = CMFCToolBarComboBoxButton::GetItemDataAll(0x802e,-1);
  DAT_1404066d4 = (undefined4)_Var1;
  uVar2 = (**(code **)(*param_1 + 0x2d8))(param_1);
  FUN_1401643b8(uVar2,0,0,0);
  return;
}


=== FUN_1400e9dc0 1400e9dc0

undefined8 FUN_1400e9dc0(longlong param_1,longlong param_2)

{
  if (param_2 == 0x7f) {
    CMFCToolBarComboBoxButton::SelectItem
              (*(CMFCToolBarComboBoxButton **)(param_1 + 0x8b48),(longlong)DAT_1404066d0);
    CMFCToolBarComboBoxButton::SelectItem
              (*(CMFCToolBarComboBoxButton **)(param_1 + 0x8b50),(longlong)DAT_1404066d4);
    FUN_140112150(param_1 + 0x2e00,0x802d,*(undefined8 *)(param_1 + 0x8b48),0);
    FUN_140112150(param_1 + 0x2e00,0x802e,*(undefined8 *)(param_1 + 0x8b50),0);
    return 0;
  }
  if (param_2 == 0x21b) {
    FUN_140112150(param_1 + 0x54a0,0x80fd,*(undefined8 *)(param_1 + 0x8b58),0);
  }
  return 0;
}


