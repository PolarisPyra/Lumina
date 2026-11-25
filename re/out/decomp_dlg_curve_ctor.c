=== FUN_14003add0 14003add0

undefined8 * FUN_14003add0(undefined8 *param_1,undefined8 param_2)

{
  FUN_140102524(param_1,0x249,param_2);
  *(undefined1 *)(param_1 + 0x2e) = 1;
  param_1[0x2f] = 0;
  param_1[0x30] = 0;
  param_1[0x31] = 0;
  *(undefined1 *)(param_1 + 0x32) = 1;
  param_1[0x33] = 0;
  param_1[0x34] = 0;
  *param_1 = CDialogInsertCurvedTimelineSpeedEvent::vftable;
  param_1[0x35] = 0x3ff0000000000000;
  param_1[0x36] = 0;
  param_1[0x37] = 0x3fdae147ae147ae1;
  param_1[0x38] = 0;
  param_1[0x39] = 0x3fe28f5c28f5c28f;
  param_1[0x3a] = 0x3ff0000000000000;
  *(undefined4 *)(param_1 + 0x3b) = 10;
  CWnd::CWnd((CWnd *)(param_1 + 0x3c));
  *(undefined ***)(param_1 + 0x3c) = CCanvasWnd::vftable;
  param_1[0x59] = 0;
  param_1[0x5a] = 0;
  CWnd::CWnd((CWnd *)(param_1 + 0x5b));
  *(undefined ***)(param_1 + 0x5b) = CDarkEdit::vftable;
  CWnd::CWnd((CWnd *)(param_1 + 0x78));
  *(undefined ***)(param_1 + 0x78) = CDarkEdit::vftable;
  CWnd::CWnd((CWnd *)(param_1 + 0x95));
  *(undefined ***)(param_1 + 0x95) = CDarkEdit::vftable;
  CWnd::CWnd((CWnd *)(param_1 + 0xb2));
  *(undefined ***)(param_1 + 0xb2) = CDarkEdit::vftable;
  CWnd::CWnd((CWnd *)(param_1 + 0xcf));
  *(undefined ***)(param_1 + 0xcf) = CDarkEdit::vftable;
  CWnd::CWnd((CWnd *)(param_1 + 0xec));
  *(undefined ***)(param_1 + 0xec) = CDarkEdit::vftable;
  CWnd::CWnd((CWnd *)(param_1 + 0x109));
  *(undefined ***)(param_1 + 0x109) = CDarkEdit::vftable;
  CWnd::CWnd((CWnd *)(param_1 + 0x126));
  *(undefined ***)(param_1 + 0x126) = CDarkSpinButtonCtrl::vftable;
  *(undefined4 *)(param_1 + 0x143) = 0;
  CWnd::CWnd((CWnd *)(param_1 + 0x144));
  *(undefined ***)(param_1 + 0x144) = CDarkComboBox::vftable;
  *(undefined1 *)(param_1 + 0x161) = 0;
  *(undefined1 *)((longlong)param_1 + 0xb14) = 0;
  param_1[0x163] = 0;
  param_1[0x164] = 0;
  param_1[0x165] = 0;
  return param_1;
}


=== FUN_14003b020 14003b020

void FUN_14003b020(undefined8 *param_1)

{
  longlong lVar1;
  longlong lVar2;
  ulonglong uVar3;
  
  *param_1 = CDialogInsertCurvedTimelineSpeedEvent::vftable;
  lVar1 = param_1[0x163];
  if (lVar1 != 0) {
    uVar3 = param_1[0x165] - lVar1 & 0xfffffffffffffff0;
    lVar2 = lVar1;
    if (0xfff < uVar3) {
      lVar2 = *(longlong *)(lVar1 + -8);
      if (0x1f < (lVar1 - lVar2) - 8U) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(lVar1 - lVar2,uVar3 + 0x27);
      }
    }
    FUN_140004c40(lVar2);
    param_1[0x163] = 0;
    param_1[0x164] = 0;
    param_1[0x165] = 0;
  }
  param_1[0x144] = CDarkComboBox::vftable;
  FUN_140128d84();
  param_1[0x126] = CDarkSpinButtonCtrl::vftable;
  FUN_140102d4c();
  param_1[0x109] = CDarkEdit::vftable;
  FUN_140128dac();
  param_1[0xec] = CDarkEdit::vftable;
  FUN_140128dac();
  param_1[0xcf] = CDarkEdit::vftable;
  FUN_140128dac();
  param_1[0xb2] = CDarkEdit::vftable;
  FUN_140128dac();
  param_1[0x95] = CDarkEdit::vftable;
  FUN_140128dac();
  param_1[0x78] = CDarkEdit::vftable;
  FUN_140128dac();
  param_1[0x5b] = CDarkEdit::vftable;
  FUN_140128dac();
  FUN_140004330(param_1 + 0x3c);
  FUN_140004cf0(param_1);
  return;
}


