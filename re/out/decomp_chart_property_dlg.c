=== FUN_14002b050 14002b050

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

CMFCPropertySheet *
FUN_14002b050(CMFCPropertySheet *param_1,undefined8 param_2,undefined8 param_3,undefined8 param_4)

{
  CPropertyPage *pCVar1;
  CPropertyPage *pCVar2;
  CWnd *this;
  longlong lVar3;
  undefined1 auStack_78 [32];
  CPropertyPage *local_58;
  CMFCPropertySheet *local_50;
  CWnd *local_48;
  undefined8 local_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_78;
  local_50 = param_1;
  local_40 = param_4;
  FUN_1401266c8(param_1,0x7e,param_2,0);
  param_1[0x7230] = (CMFCPropertySheet)0x1;
  *(undefined8 *)(param_1 + 0x7238) = 0;
  *(undefined8 *)(param_1 + 0x7240) = 0;
  *(undefined8 *)(param_1 + 0x7248) = 0;
  *(undefined8 *)(param_1 + 0x7250) = 0;
  *(undefined8 *)(param_1 + 0x7258) = 0;
  *(undefined ***)param_1 = CDialogChartProperty::vftable;
  pCVar1 = (CPropertyPage *)(param_1 + 0x7260);
  local_58 = pCVar1;
  FUN_1401226e0(pCVar1,0x6a,0);
  param_1[0x73e0] = (CMFCPropertySheet)0x1;
  *(undefined8 *)(param_1 + 0x73e8) = 0;
  *(undefined8 *)(param_1 + 0x73f0) = 0;
  *(undefined8 *)(param_1 + 0x73f8) = 0;
  *(undefined ***)pCVar1 = CDialogChartProperty_General::vftable;
  *(undefined8 *)(param_1 + 0x7408) = 0;
  *(undefined ***)(param_1 + 0x7400) = CFont::vftable;
  FUN_140115d90(param_1 + 0x7410);
  *(undefined8 *)(param_1 + 0x7ac8) = 0;
  *(undefined8 *)(param_1 + 0x7ad0) = 0;
  *(undefined8 *)(param_1 + 0x7ad8) = 0;
  *(undefined8 *)(param_1 + 0x7ae0) = 0;
  *(undefined8 *)(param_1 + 0x7ae8) = 0;
  *(undefined8 *)(param_1 + 0x7af0) = 0;
  *(undefined8 *)(param_1 + 0x7af8) = 0;
  *(undefined8 *)(param_1 + 0x7b00) = 0;
  *(undefined8 *)(param_1 + 0x7b08) = 0;
  *(undefined8 *)(param_1 + 0x7b10) = 0;
  *(undefined8 *)(param_1 + 0x7b18) = 0;
  *(undefined8 *)(param_1 + 0x7b20) = 0;
  *(undefined8 *)(param_1 + 0x7b28) = 0;
  *(undefined8 *)(param_1 + 0x7b30) = 0;
  *(undefined8 *)(param_1 + 0x7b38) = 0;
  *(undefined8 *)(param_1 + 0x7b40) = 0;
  *(undefined8 *)(param_1 + 0x7b48) = 0;
  *(undefined8 *)(param_1 + 0x7b50) = 0;
  *(undefined8 *)(param_1 + 0x7b58) = 0;
  *(undefined8 *)(param_1 + 0x7b60) = 0;
  *(undefined8 *)(param_1 + 0x7b68) = 0;
  *(undefined8 *)(param_1 + 0x7b70) = 0;
  *(undefined8 *)(param_1 + 0x7b78) = 0;
  *(undefined8 *)(param_1 + 0x7b80) = 0;
  *(undefined8 *)(param_1 + 0x7b88) = 0;
  *(undefined8 *)(param_1 + 0x7b90) = 0;
  *(undefined8 *)(param_1 + 0x7b98) = 0;
  *(undefined8 *)(param_1 + 0x7ba0) = 0;
  *(undefined8 *)(param_1 + 0x7ba8) = 0;
  *(undefined8 *)(param_1 + 0x7bb0) = 0;
  *(undefined8 *)(param_1 + 0x7bb8) = 0;
  *(undefined8 *)(param_1 + 0x7bc0) = 0;
  *(undefined8 *)(param_1 + 0x7bc8) = 0;
  *(undefined8 *)(param_1 + 0x7bd0) = 0;
  lVar3 = FUN_1401210a8(pCVar1);
  *(uint *)(lVar3 + 4) = *(uint *)(lVar3 + 4) | 0x20;
  pCVar2 = (CPropertyPage *)(param_1 + 0x7bd8);
  local_58 = pCVar2;
  FUN_1401226e0(pCVar2,0x140,0);
  param_1[0x7d58] = (CMFCPropertySheet)0x1;
  *(undefined8 *)(param_1 + 0x7d60) = 0;
  *(undefined8 *)(param_1 + 0x7d68) = 0;
  *(undefined8 *)(param_1 + 0x7d70) = 0;
  *(undefined ***)pCVar2 = CDialogChartProperty_Comment::vftable;
  this = (CWnd *)(param_1 + 0x7d78);
  local_48 = this;
  CWnd::CWnd(this);
  *(undefined ***)this = CDarkEdit::vftable;
  lVar3 = FUN_1401210a8(pCVar2);
  *(uint *)(lVar3 + 4) = *(uint *)(lVar3 + 4) | 0x20;
  *(undefined8 *)(param_1 + 0x7e60) = param_3;
  FUN_1400034a0(param_1 + 0x7e68,param_4);
  *(uint *)(param_1 + 0xec) = *(uint *)(param_1 + 0xec) | 0x280;
  CMFCPropertySheet::AddPage(param_1,pCVar1);
  CMFCPropertySheet::AddPage(param_1,pCVar2);
  FUN_140002a40(param_4);
  return param_1;
}


