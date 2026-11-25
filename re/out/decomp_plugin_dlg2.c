=== CDialogManagePlugins::vftable <- FUN_14003f0b0 14003f0b0

void FUN_14003f0b0(undefined8 *param_1)

{
  *param_1 = CDialogManagePlugins::vftable;
  param_1[0xaa] = CDarkEdit::vftable;
  FUN_140128dac();
  param_1[0x8d] = CDarkEdit::vftable;
  FUN_140128dac();
  param_1[0x70] = CDarkEdit::vftable;
  FUN_140128dac();
  param_1[0x35] = CDarkListCtrl::vftable;
  param_1[0x52] = CDarkHeaderCtrl::vftable;
  FUN_140102c58();
  FUN_140102cc4(param_1 + 0x35);
  FUN_140004cf0(param_1);
  return;
}


=== CDialogManagePlugins::vftable <- FUN_1400bef80 1400bef80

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


=== CMargretePluginContextImpl::vftable <- FUN_1400e2b50 1400e2b50

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400e2b50(longlong param_1,uint param_2)

{
  longlong *plVar1;
  longlong lVar2;
  undefined1 auStack_48 [32];
  longlong *local_28;
  longlong *local_20;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_48;
  if ((((ulonglong)((DAT_140406910 - DAT_140406908) / 0xb0) < (ulonglong)param_2) &&
      (lVar2 = (ulonglong)(param_2 - 0x2008) * 0xb0 + DAT_140406908, *(char *)(lVar2 + 0x80) != '\0'
      )) && (*(longlong *)(lVar2 + 0xa8) != 0)) {
    local_20 = (longlong *)0x0;
    local_28 = (longlong *)FUN_1400f3188(0x28);
    if (local_28 == (longlong *)0x0) {
      plVar1 = (longlong *)0x0;
    }
    else {
      *local_28 = 0;
      local_28[1] = 0;
      local_28[2] = 0;
      local_28[3] = 0;
      local_28[4] = 0;
      *local_28 = (longlong)CMargretePluginContextImpl::vftable;
      local_28[1] = 0;
      local_28[2] = 0;
      local_28[3] = 0;
      *(undefined4 *)(local_28 + 4) = 0;
      plVar1 = local_28;
    }
    if (*(code **)*plVar1 == FUN_1400d4f10) {
      *(int *)(plVar1 + 4) = (int)plVar1[4] + 1;
    }
    else {
      (**(code **)*plVar1)(plVar1);
    }
    plVar1[1] = *(longlong *)(param_1 + 0xe8);
    plVar1[2] = param_1;
    local_20 = plVar1;
    (**(code **)(**(longlong **)(lVar2 + 0xa8) + 0x20))(*(longlong **)(lVar2 + 0xa8),plVar1);
    (**(code **)(*plVar1 + 8))(plVar1);
  }
  return 1;
}


