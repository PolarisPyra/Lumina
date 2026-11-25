=== FUN_1400399d0 1400399d0

undefined ** FUN_1400399d0(void)

{
  return &PTR_FUN_14034c048;
}


=== FUN_1400399e0 1400399e0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400399e0(longlong param_1)

{
  int iVar1;
  wchar_t **ppwVar2;
  undefined8 ****ppppuVar3;
  undefined1 auStack_108 [32];
  undefined8 ****local_e8 [3];
  ulonglong local_d0;
  wchar_t *local_b8 [20];
  wchar_t *local_18 [2];
  
  local_18[0] = (wchar_t *)(DAT_1403f19c0 ^ (ulonglong)auStack_108);
  FUN_1400ffcbc();
  if (*(char *)(param_1 + 400) != '\0') {
    FUN_14008f360(*(undefined8 *)(param_1 + 0x198));
  }
  FUN_14008e200(param_1);
  iVar1 = 1;
  do {
    FUN_140005450(local_e8,iVar1);
    ppppuVar3 = local_e8;
    if (7 < local_d0) {
      ppppuVar3 = local_e8[0];
    }
    SendMessageW(*(HWND *)(param_1 + 0x1f0),0x143,0,(LPARAM)ppppuVar3);
    FUN_140002a40(local_e8);
    iVar1 = iVar1 + 1;
  } while (iVar1 < 0x11);
  local_b8[0] = L"1";
  ppwVar2 = local_b8;
  local_b8[1] = L"2";
  local_b8[2] = L"3";
  local_b8[3] = L"4";
  local_b8[4] = L"8";
  local_b8[5] = L"12";
  local_b8[6] = L"16";
  local_b8[7] = L"24";
  local_b8[8] = L"32";
  local_b8[9] = L"48";
  local_b8[10] = L"64";
  local_b8[0xb] = L"96";
  local_b8[0xc] = L"128";
  local_b8[0xd] = L"192";
  local_b8[0xe] = L"240 *";
  local_b8[0xf] = L"384";
  local_b8[0x10] = L"480 *";
  local_b8[0x11] = L"640 *";
  local_b8[0x12] = L"960 *";
  local_b8[0x13] = L"1920 *";
  do {
    SendMessageW(*(HWND *)(param_1 + 0x2e0),0x143,0,(LPARAM)*ppwVar2);
    ppwVar2 = ppwVar2 + 1;
  } while (ppwVar2 != local_b8 + 0x14);
  FUN_140005450(local_e8,*(undefined4 *)(param_1 + 0x1a8));
  ppppuVar3 = local_e8;
  if (7 < local_d0) {
    ppppuVar3 = local_e8[0];
  }
  SendMessageW(*(HWND *)(param_1 + 0x1f0),0x14d,0xffffffffffffffff,(LPARAM)ppppuVar3);
  FUN_140002a40(local_e8);
  FUN_140005450(local_e8,*(undefined4 *)(param_1 + 0x1ac));
  ppppuVar3 = local_e8;
  if (7 < local_d0) {
    ppppuVar3 = local_e8[0];
  }
  SendMessageW(*(HWND *)(param_1 + 0x2e0),0x14d,0xffffffffffffffff,(LPARAM)ppppuVar3);
  FUN_140002a40(local_e8);
  return 1;
}


=== FUN_140039c30 140039c30

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140039c30(longlong param_1)

{
  int *piVar1;
  int iVar2;
  undefined4 uVar3;
  undefined4 uVar4;
  longlong *plVar5;
  undefined1 auStack_38 [32];
  longlong local_18;
  ulonglong local_10;
  
  local_10 = DAT_1403f19c0 ^ (ulonglong)auStack_38;
  uVar4 = 0;
  local_18 = 0;
  plVar5 = (longlong *)FUN_140101490();
  if (plVar5 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  local_18 = (**(code **)(*plVar5 + 0x18))(plVar5);
  local_18 = local_18 + 0x18;
  FUN_1400f634c(param_1 + 0x1b0,&local_18);
  iVar2 = FUN_1402a8c84(local_18);
  if (iVar2 < 1) {
    uVar3 = 0;
  }
  else {
    uVar3 = FUN_1402a8c84(local_18);
  }
  *(undefined4 *)(param_1 + 0x1a8) = uVar3;
  FUN_1400f634c(param_1 + 0x2a0,&local_18);
  iVar2 = FUN_1402a8c84(local_18);
  if (0 < iVar2) {
    uVar4 = FUN_1402a8c84(local_18);
  }
  *(undefined4 *)(param_1 + 0x1ac) = uVar4;
  FUN_1400ffd50(param_1);
  LOCK();
  piVar1 = (int *)(local_18 + -8);
  iVar2 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar2 < 2) {
    (**(code **)(**(longlong **)(local_18 + -0x18) + 8))();
  }
  return;
}


