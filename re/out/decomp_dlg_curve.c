=== FUN_14003c120 14003c120

undefined ** FUN_14003c120(void)

{
  return &PTR_FUN_14034d020;
}


=== DoDataExchange 14003b160

/* Library Function - Single Match
    protected: virtual void __cdecl CMFCToolBarsToolsPropertyPage::DoDataExchange(class
   CDataExchange * __ptr64) __ptr64
   
   Library: Visual Studio 2015 Release */

void __thiscall
CMFCToolBarsToolsPropertyPage::DoDataExchange
          (CMFCToolBarsToolsPropertyPage *this,CDataExchange *param_1)

{
  FUN_140102178(param_1,0x46c,this + 0x1e0);
  FUN_140102178(param_1,0x46f,this + 0x2d8);
  FUN_140102178(param_1,0x470,this + 0x3c0);
  FUN_140102178(param_1,0x471,this + 0x4a8);
  FUN_140102178(param_1,1099,this + 0x590);
  FUN_140102178(param_1,0x44c,this + 0x678);
  FUN_140102178(param_1,0x44d,this + 0x760);
  FUN_140102178(param_1,0x44e,this + 0x848);
  FUN_140102178(param_1,0x46e,this + 0x930);
  FUN_140102178(param_1,0x408,this + 0xa20);
  return;
}


=== FUN_14003c130 14003c130

undefined8 FUN_14003c130(longlong param_1)

{
  undefined **ppuVar1;
  
  FUN_1400ffcbc();
  if (*(char *)(param_1 + 400) != '\0') {
    FUN_14008f360(*(undefined8 *)(param_1 + 0x198));
  }
  FUN_14008e200(param_1);
  SendMessageW(*(HWND *)(param_1 + 0x970),0x46f,1,0x1e);
  SendMessageW(*(HWND *)(param_1 + 0xa60),0x143,0,0x14034796c);
  ppuVar1 = &PTR_u_InSine_1403f2820;
  do {
    if (*ppuVar1 != (undefined *)0x0) {
      SendMessageW(*(HWND *)(param_1 + 0xa60),0x143,0,(LPARAM)*ppuVar1);
    }
    ppuVar1 = ppuVar1 + 5;
  } while (ppuVar1 != (undefined **)&DAT_1403f2a28);
  FUN_14003bea0(param_1);
  FUN_14003b550(param_1);
  return 1;
}


=== FUN_14003c200 14003c200

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14003c200(longlong param_1)

{
  undefined8 *puVar1;
  double dVar2;
  double dVar3;
  int iVar4;
  longlong lVar5;
  ulonglong uVar6;
  int iVar7;
  undefined1 auStack_b8 [32];
  int local_98;
  undefined4 uStack_94;
  double dStack_90;
  double local_88;
  double local_80;
  longlong local_78 [14];
  
  local_78[8] = DAT_1403f19c0 ^ (ulonglong)auStack_b8;
  lVar5 = *(longlong *)(param_1 + 0xb18);
  if (lVar5 != *(longlong *)(param_1 + 0xb20)) {
    *(longlong *)(param_1 + 0xb20) = lVar5;
  }
  local_78[0] = 0;
  local_78[1] = 0;
  local_78[2] = 0;
  local_78[3] = 0;
  local_78[4] = 0;
  local_78[5] = 0;
  local_78[6] = 0;
  local_78[7] = 0;
  FUN_14003b250(param_1,local_78);
  dVar3 = DAT_140398750;
  dVar2 = DAT_140398678;
  iVar7 = 0;
  iVar4 = *(int *)(param_1 + 0x1d8);
  if (-1 < iVar4 + 1) {
    do {
      FUN_140008fe0(local_78,&local_88,(double)iVar7 / (double)(iVar4 + 1));
      local_98 = (int)(local_88 * dVar3);
      dStack_90 = (dVar2 - local_80) * *(double *)(param_1 + 0x1a8) +
                  local_80 * *(double *)(param_1 + 0x1b0);
      puVar1 = *(undefined8 **)(param_1 + 0xb20);
      if (puVar1 == *(undefined8 **)(param_1 + 0xb28)) {
        FUN_14003cb70((longlong *)(param_1 + 0xb18),puVar1,&local_98);
      }
      else {
        *puVar1 = CONCAT44(uStack_94,local_98);
        puVar1[1] = dStack_90;
        *(longlong *)(param_1 + 0xb20) = *(longlong *)(param_1 + 0xb20) + 0x10;
      }
      iVar7 = iVar7 + 1;
      iVar4 = *(int *)(param_1 + 0x1d8);
    } while (iVar7 <= iVar4 + 1);
  }
  FUN_1400ffd50(param_1);
  if (local_78[5] != 0) {
    uVar6 = local_78[7] - local_78[5] & 0xfffffffffffffff0;
    lVar5 = local_78[5];
    if (0xfff < uVar6) {
      uVar6 = uVar6 + 0x27;
      lVar5 = *(longlong *)(local_78[5] + -8);
      if (0x1f < (local_78[5] - lVar5) - 8U) goto LAB_14003c3ee;
    }
    FUN_140004c40(lVar5,uVar6);
    local_78[5] = 0;
    local_78[6] = 0;
    local_78[7] = 0;
  }
  if (local_78[0] != 0) {
    uVar6 = local_78[2] - local_78[0] & 0xfffffffffffffff0;
    if (0xfff < uVar6) {
      uVar6 = uVar6 + 0x27;
      lVar5 = *(longlong *)(local_78[0] + -8);
      if (0x1f < (local_78[0] - lVar5) - 8U) {
LAB_14003c3ee:
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(lVar5,uVar6);
      }
    }
    FUN_140004c40();
  }
  return;
}


