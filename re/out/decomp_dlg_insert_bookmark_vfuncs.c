=== DoDataExchange 14003a470

/* Library Function - Multiple Matches With Same Base Name
    protected: virtual void __cdecl CMFCImageEditorDialog::DoDataExchange(class CDataExchange *
   __ptr64) __ptr64
    protected: virtual void __cdecl CMFCMousePropertyPage::DoDataExchange(class CDataExchange *
   __ptr64) __ptr64
    protected: virtual void __cdecl COutlookOptionsDlg::DoDataExchange(class CDataExchange *
   __ptr64) __ptr64
   
   Library: Visual Studio 2015 Release */

void DoDataExchange(longlong param_1,undefined8 param_2)

{
  FUN_140102178(param_2,0x43a,param_1 + 0x1c8);
  FUN_140102178(param_2,0x43b,param_1 + 0x2b0);
  FUN_140102178(param_2,1,param_1 + 0x398);
  FUN_140102178(param_2,0x43c,param_1 + 0x488);
  return;
}


=== FUN_14003a4e0 14003a4e0

undefined ** FUN_14003a4e0(void)

{
  return &PTR_FUN_14034c7c8;
}


=== FUN_14003a4f0 14003a4f0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_14003a4f0(longlong param_1)

{
  int *piVar1;
  int iVar2;
  undefined4 *puVar3;
  HPALETTE pHVar4;
  undefined8 ***pppuVar5;
  undefined8 *puVar6;
  undefined4 uVar7;
  undefined1 auStack_e8 [32];
  int local_c8;
  undefined4 uStack_c4;
  undefined4 local_c0;
  undefined4 uStack_bc;
  undefined4 uStack_b8;
  undefined4 uStack_b4;
  undefined4 local_b0;
  undefined4 uStack_ac;
  undefined4 uStack_a8;
  undefined4 uStack_a4;
  undefined1 local_a0 [32];
  LOGPALETTE local_80;
  undefined4 local_78;
  undefined4 local_74;
  undefined4 local_70;
  undefined4 local_6c;
  undefined4 local_68;
  undefined4 local_64;
  undefined4 local_60;
  undefined4 local_5c;
  undefined4 local_58;
  undefined4 local_54;
  undefined4 local_50;
  undefined8 ***local_48;
  undefined8 uStack_40;
  ulonglong local_30;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_e8;
  FUN_1400ffcbc();
  if (*(char *)(param_1 + 400) != '\0') {
    FUN_14008f360(*(undefined8 *)(param_1 + 0x198));
  }
  uVar7 = FUN_14008e200(param_1);
  if ((*(longlong *)(param_1 + 0x1c0) != 0) && (*(longlong *)(param_1 + 0x1b0) != 0)) {
    FUN_140048df0(*(longlong *)(param_1 + 0x1b0),&local_c8,
                  *(undefined4 *)(*(longlong *)(param_1 + 0x1c0) + 0x10));
    FUN_140005450(&local_80,uStack_c4);
    FUN_140005450(local_a0,local_c8 + 1);
    puVar3 = (undefined4 *)FUN_140008910(local_a0,&DAT_1403484c0,2);
    local_c0 = *puVar3;
    uStack_bc = puVar3[1];
    uStack_b8 = puVar3[2];
    uStack_b4 = puVar3[3];
    local_b0 = puVar3[4];
    uStack_ac = puVar3[5];
    uStack_a8 = puVar3[6];
    uStack_a4 = puVar3[7];
    *(undefined8 *)(puVar3 + 4) = 0;
    *(undefined8 *)(puVar3 + 6) = 7;
    *(undefined2 *)puVar3 = 0;
    FUN_140007f40(&local_48,local_b0,&local_c0,&local_80);
    FUN_140002a40(&local_c0);
    FUN_140002a40(local_a0);
    FUN_140002a40(&local_80);
    pppuVar5 = &local_48;
    if (7 < local_30) {
      pppuVar5 = local_48;
    }
    FUN_1400fee54(param_1 + 0x1c8,pppuVar5);
    puVar6 = (undefined8 *)(*(longlong *)(param_1 + 0x1c0) + 0x18);
    if (7 < *(ulonglong *)(*(longlong *)(param_1 + 0x1c0) + 0x30)) {
      puVar6 = (undefined8 *)*puVar6;
    }
    FUN_1400fee54(param_1 + 0x2b0,puVar6);
    CMFCColorButton::SetColor
              ((CMFCColorButton *)(param_1 + 0x488),
               (uint)*(uint3 *)(*(longlong *)(param_1 + 0x1c0) + 0x38));
    uVar7 = FUN_140002a40(&local_48);
  }
  if (*(char *)(param_1 + 0x1a8) != '\0') {
    puVar6 = (undefined8 *)FUN_1400c0ae0(uVar7,&local_c8,0x21d);
    uVar7 = FUN_1400fee54(param_1,*puVar6);
    LOCK();
    piVar1 = (int *)(CONCAT44(uStack_c4,local_c8) + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      uVar7 = (**(code **)(**(longlong **)(CONCAT44(uStack_c4,local_c8) + -0x18) + 8))();
    }
    puVar6 = (undefined8 *)FUN_1400c0ae0(uVar7,&local_c8,0x21e);
    uVar7 = FUN_1400fee54(param_1 + 0x398,*puVar6);
    LOCK();
    piVar1 = (int *)(CONCAT44(uStack_c4,local_c8) + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      uVar7 = (**(code **)(**(longlong **)(CONCAT44(uStack_c4,local_c8) + -0x18) + 8))();
    }
  }
  puVar6 = (undefined8 *)FUN_1400c0ae0(uVar7,&local_c8,0x1e3);
  FUN_14012da80(param_1 + 0x488,*puVar6,1);
  LOCK();
  piVar1 = (int *)(CONCAT44(uStack_c4,local_c8) + -8);
  iVar2 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar2 < 2) {
    (**(code **)(**(longlong **)(CONCAT44(uStack_c4,local_c8) + -0x18) + 8))();
  }
  local_80.palVersion = 0x300;
  local_80.palNumEntries = 0xc;
  local_80.palPalEntry[0].peRed = '\0';
  local_80.palPalEntry[0].peGreen = '\0';
  local_80.palPalEntry[0].peBlue = '\0';
  local_80.palPalEntry[0].peFlags = '\0';
  local_78 = 0x808080;
  local_74 = 0xc0c0c0;
  local_70 = 0xffffff;
  local_6c = 0x150088;
  local_68 = 0x241ced;
  local_64 = 0x277fff;
  local_60 = 0xf2ff;
  local_5c = 0x4cb122;
  local_58 = 0xe8a200;
  local_54 = 0xcc483f;
  local_50 = 0xa449a3;
  uStack_40 = 0;
  local_48 = (undefined8 ***)CPalette::vftable;
  pHVar4 = CreatePalette(&local_80);
  Attach(&local_48,pHVar4);
  FUN_14012e8cc(param_1 + 0x488,&local_48);
  local_48 = (undefined8 ***)CPalette::vftable;
  FUN_140006010(&local_48);
  return 1;
}


=== FUN_14003a7f0 14003a7f0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14003a7f0(longlong param_1)

{
  int *piVar1;
  int iVar2;
  undefined4 uVar3;
  longlong *plVar4;
  longlong lVar5;
  undefined1 auStack_38 [32];
  longlong local_18;
  ulonglong local_10;
  
  local_10 = DAT_1403f19c0 ^ (ulonglong)auStack_38;
  if ((*(longlong *)(param_1 + 0x1c0) != 0) && (*(longlong *)(param_1 + 0x1b0) != 0)) {
    local_18 = 0;
    plVar4 = (longlong *)FUN_140101490();
    if (plVar4 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
      FUN_140005e10(0x80004005);
    }
    local_18 = (**(code **)(*plVar4 + 0x18))(plVar4);
    local_18 = local_18 + 0x18;
    FUN_1400f634c(param_1 + 0x2b0,&local_18);
    lVar5 = -1;
    do {
      lVar5 = lVar5 + 1;
    } while (*(short *)(local_18 + lVar5 * 2) != 0);
    FUN_14000cf80(*(longlong *)(param_1 + 0x1c0) + 0x18);
    lVar5 = *(longlong *)(param_1 + 0x1c0);
    uVar3 = *(undefined4 *)(param_1 + 0xfb0);
    *(char *)(lVar5 + 0x3a) = (char)((uint)uVar3 >> 0x10);
    *(char *)(lVar5 + 0x39) = (char)((uint)uVar3 >> 8);
    *(char *)(lVar5 + 0x38) = (char)uVar3;
    *(undefined1 *)(lVar5 + 0x3b) = 0xff;
    LOCK();
    piVar1 = (int *)(local_18 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_18 + -0x18) + 8))();
    }
  }
  FUN_1400ffd50(param_1);
  return;
}


=== FUN_14003a970 14003a970

undefined ** FUN_14003a970(void)

{
  return &PTR_s_CDialogInsertBPMEvent_14034ced0;
}


