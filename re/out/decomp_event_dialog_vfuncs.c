=== FUN_14003ab70 14003ab70

undefined ** FUN_14003ab70(void)

{
  return &PTR_FUN_14034cb60;
}


=== FUN_14003f040 14003f040

undefined ** FUN_14003f040(void)

{
  return &PTR_FUN_14034ddf0;
}


=== FUN_140039ef0 140039ef0

undefined ** FUN_140039ef0(void)

{
  return &PTR_FUN_14034c410;
}


=== FUN_14003cfe0 14003cfe0

undefined ** FUN_14003cfe0(void)

{
  return &PTR_FUN_14034d510;
}


=== FUN_14003ab20 14003ab20

void FUN_14003ab20(longlong param_1,undefined8 param_2)

{
  FUN_140102178(param_2,0x3e9,param_1 + 0x1b0);
  FUN_140102178(param_2,0x3ed,param_1 + 0x298);
  return;
}


=== FUN_14003ab80 14003ab80

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_14003ab80(longlong param_1)

{
  undefined1 auStack_78 [32];
  undefined1 local_58 [64];
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_78;
  FUN_1400ffcbc();
  if (*(char *)(param_1 + 400) != '\0') {
    FUN_14008f360(*(undefined8 *)(param_1 + 0x198));
  }
  FUN_14008e200(param_1);
  SendMessageW(*(HWND *)(param_1 + 0x2d8),0x46f,1,1000);
  SendMessageW(*(HWND *)(param_1 + 0x2d8),0x471,0,(longlong)(int)*(float *)(param_1 + 0x1a8));
  FUN_140008b80(local_58,0x20,L"%.2f",(double)*(float *)(param_1 + 0x1a8));
  FUN_1400fee54(param_1 + 0x1b0,local_58);
  return 1;
}


=== FUN_14003cff0 14003cff0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_14003cff0(longlong param_1)

{
  undefined1 auStack_78 [32];
  undefined1 local_58 [64];
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_78;
  FUN_1400ffcbc();
  if (*(char *)(param_1 + 400) != '\0') {
    FUN_14008f360(*(undefined8 *)(param_1 + 0x198));
  }
  FUN_14008e200(param_1);
  SendMessageW(*(HWND *)(param_1 + 0x2d8),0x46f,0xfffffffffffffc00,0x400);
  SendMessageW(*(HWND *)(param_1 + 0x2d8),0x471,0,(longlong)(int)*(float *)(param_1 + 0x1a8));
  FUN_140008b80(local_58,0x20,L"%.2f",(double)*(float *)(param_1 + 0x1a8));
  FUN_1400fee54(param_1 + 0x1b0,local_58);
  return 1;
}


=== FUN_140004e10 140004e10

void FUN_140004e10(longlong param_1,undefined8 param_2)

{
  FUN_140102178(param_2,0x3ec,param_1 + 0x1b0);
  FUN_140102178(param_2,0x3ed,param_1 + 0x2a0);
  return;
}


=== FUN_140039f00 140039f00

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_140039f00(longlong param_1)

{
  int iVar1;
  undefined **ppuVar2;
  undefined8 ****ppppuVar3;
  undefined1 auStack_e8 [32];
  undefined8 ****local_c8 [3];
  ulonglong local_b0;
  undefined *local_98 [16];
  undefined *local_18 [2];
  
  local_18[0] = (undefined *)(DAT_1403f19c0 ^ (ulonglong)auStack_e8);
  FUN_1400ffcbc();
  if (*(char *)(param_1 + 400) != '\0') {
    FUN_14008f360(*(undefined8 *)(param_1 + 0x198));
  }
  FUN_14008e200(param_1);
  iVar1 = 1;
  do {
    FUN_140005450(local_c8,iVar1);
    ppppuVar3 = local_c8;
    if (7 < local_b0) {
      ppppuVar3 = local_c8[0];
    }
    SendMessageW(*(HWND *)(param_1 + 0x1f0),0x143,0,(LPARAM)ppppuVar3);
    FUN_140002a40(local_c8);
    iVar1 = iVar1 + 1;
  } while (iVar1 < 0x11);
  local_98[0] = (undefined *)&DAT_140347924;
  ppuVar2 = local_98;
  local_98[1] = &DAT_140347e88;
  local_98[2] = &DAT_140347e8c;
  local_98[3] = &DAT_140347e90;
  local_98[4] = &DAT_140347e94;
  local_98[5] = &DAT_140347e98;
  local_98[6] = &DAT_140347ea0;
  local_98[7] = &DAT_140347ea8;
  local_98[8] = &DAT_140347eb0;
  local_98[9] = &DAT_140347eb8;
  local_98[10] = &DAT_140347ec0;
  local_98[0xb] = &DAT_140347ec8;
  local_98[0xc] = &DAT_140347ed0;
  local_98[0xd] = &DAT_140347ed8;
  local_98[0xe] = &DAT_140347ef0;
  local_98[0xf] = &DAT_14034c408;
  do {
    SendMessageW(*(HWND *)(param_1 + 0x2e0),0x143,0,(LPARAM)*ppuVar2);
    ppuVar2 = ppuVar2 + 1;
  } while (ppuVar2 != local_98 + 0x10);
  FUN_140005450(local_c8,*(undefined4 *)(param_1 + 0x1a8));
  ppppuVar3 = local_c8;
  if (7 < local_b0) {
    ppppuVar3 = local_c8[0];
  }
  SendMessageW(*(HWND *)(param_1 + 0x1f0),0x14d,0xffffffffffffffff,(LPARAM)ppppuVar3);
  FUN_140002a40(local_c8);
  FUN_140005450(local_c8,*(undefined4 *)(param_1 + 0x1ac));
  ppppuVar3 = local_c8;
  if (7 < local_b0) {
    ppppuVar3 = local_c8[0];
  }
  SendMessageW(*(HWND *)(param_1 + 0x2e0),0x14d,0xffffffffffffffff,(LPARAM)ppppuVar3);
  FUN_140002a40(local_c8);
  return 1;
}


