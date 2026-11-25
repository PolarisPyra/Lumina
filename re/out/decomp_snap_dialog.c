=== CDialogCustomSnapTick::vftable <- FUN_1400398f0 1400398f0

undefined8 * FUN_1400398f0(undefined8 *param_1,ulonglong param_2)

{
  *param_1 = CDialogCustomSnapTick::vftable;
  param_1[0x54] = CDarkComboBox::vftable;
  FUN_140128d84();
  param_1[0x36] = CDarkComboBox::vftable;
  FUN_140128d84();
  FUN_140004cf0(param_1);
  if ((param_2 & 1) != 0) {
    if ((param_2 & 4) == 0) {
      FUN_1400f3180();
      return param_1;
    }
    _guard_check_icall(param_1,0x390);
  }
  return param_1;
}


=== CDialogCustomSnapTick::vftable <- ~CSmartDockingGroupGuide 140039980

/* Library Function - Single Match
    public: virtual __cdecl CSmartDockingGroupGuide::~CSmartDockingGroupGuide(void) __ptr64
   
   Library: Visual Studio 2015 Release */

void __thiscall CSmartDockingGroupGuide::~CSmartDockingGroupGuide(CSmartDockingGroupGuide *this)

{
  *(undefined ***)this = CDialogCustomSnapTick::vftable;
  *(undefined ***)(this + 0x2a0) = CDarkComboBox::vftable;
  FUN_140128d84();
  *(undefined ***)(this + 0x1b0) = CDarkComboBox::vftable;
  FUN_140128d84();
  FUN_140004cf0(this);
  return;
}


=== CDialogCustomSnapTick::vftable <- FUN_1400e9fc0 1400e9fc0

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


=== PTR_s_CDialogCustomSnapTick_14034c3c0 <- FUN_1400398e0 1400398e0

undefined ** FUN_1400398e0(void)

{
  return &PTR_s_CDialogCustomSnapTick_14034c3c0;
}


