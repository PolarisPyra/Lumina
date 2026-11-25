=== FUN_140004e60 140004e60

undefined ** FUN_140004e60(void)

{
  return &PTR_FUN_140347f38;
}


=== FUN_140004ed0 140004ed0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_140004ed0(longlong param_1)

{
  int iVar1;
  int iVar2;
  int iVar3;
  undefined8 ****ppppuVar4;
  int iVar5;
  wchar_t **ppwVar6;
  ulonglong uVar7;
  int iVar8;
  ulonglong uVar9;
  double dVar10;
  undefined1 auStack_128 [32];
  undefined8 local_108;
  undefined8 ****local_f8 [3];
  ulonglong local_e0;
  wchar_t *local_c8 [20];
  wchar_t *local_28 [2];
  
  local_28[0] = (wchar_t *)(DAT_1403f19c0 ^ (ulonglong)auStack_128);
  uVar7 = 0;
  FUN_1400ffcbc();
  if (*(char *)(param_1 + 400) != '\0') {
    FUN_14008f360(*(undefined8 *)(param_1 + 0x198));
  }
  FUN_14008e200(param_1);
  iVar5 = 1;
  do {
    FUN_140005450(local_f8,iVar5);
    ppppuVar4 = local_f8;
    if (7 < local_e0) {
      ppppuVar4 = local_f8[0];
    }
    SendMessageW(*(HWND *)(param_1 + 0x1f0),0x143,0,(LPARAM)ppppuVar4);
    FUN_140002a40(local_f8);
    iVar5 = iVar5 + 1;
  } while (iVar5 < 0x11);
  local_c8[0] = L"1";
  local_c8[1] = L"2";
  local_c8[2] = L"3";
  local_c8[3] = L"4";
  local_c8[4] = L"8";
  local_c8[5] = L"12";
  local_c8[6] = L"16";
  local_c8[7] = L"24";
  local_c8[8] = L"32";
  local_c8[9] = L"48";
  local_c8[10] = L"64";
  local_c8[0xb] = L"96";
  local_c8[0xc] = L"128";
  local_c8[0xd] = L"192";
  local_c8[0xe] = L"240 *";
  local_c8[0xf] = L"384";
  local_c8[0x10] = L"480 *";
  local_c8[0x11] = L"640 *";
  local_c8[0x12] = L"960 *";
  local_c8[0x13] = L"1920 *";
  ppwVar6 = local_c8;
  do {
    SendMessageW(*(HWND *)(param_1 + 0x2e0),0x143,0,(LPARAM)*ppwVar6);
    iVar5 = DAT_1404066d0;
    ppwVar6 = ppwVar6 + 1;
  } while (ppwVar6 != local_c8 + 0x14);
  local_108 = 0;
  if (*(int *)(param_1 + 0x1a8) == 0x7fffffff) {
    FUN_1400fecd8(param_1,0x44c,0xf1,1);
  }
  else if (*(int *)(param_1 + 0x1a8) == 0) {
    FUN_1400fecd8(param_1,0x44d,0xf1,1);
  }
  else {
    FUN_1400fecd8(param_1,1099,0xf1,1);
    iVar5 = *(int *)(param_1 + 0x1a8);
  }
  dVar10 = floor(((double)iVar5 / DAT_140398750) * DAT_140398750);
  iVar5 = (int)dVar10;
  if (iVar5 == 0) {
    uVar9 = 4;
  }
  else {
    iVar1 = iVar5;
    iVar8 = 0x780;
    if (iVar5 < 0x780) {
      iVar1 = 0x780;
      iVar8 = iVar5;
    }
    iVar2 = iVar1 % iVar8;
    while (iVar2 != 0) {
      iVar3 = iVar1 % iVar8;
      iVar2 = iVar8 % iVar3;
      iVar1 = iVar8;
      iVar8 = iVar3;
    }
    iVar1 = (int)(0x780 / (longlong)iVar8);
    if (iVar1 == 1) {
      iVar8 = (int)((iVar8 >> 0x1f & 3U) + iVar8) >> 2;
    }
    else if (iVar1 == 2) {
      iVar8 = iVar8 / 2;
    }
    uVar7 = (longlong)iVar5 / (longlong)iVar8 & 0xffffffff;
    uVar9 = 0x780 / (longlong)iVar8 & 0xffffffff;
  }
  FUN_140005450(local_f8,uVar7);
  ppppuVar4 = local_f8;
  if (7 < local_e0) {
    ppppuVar4 = local_f8[0];
  }
  FUN_1400fee54(param_1 + 0x1b0,ppppuVar4);
  FUN_140002a40(local_f8);
  FUN_140005450(local_f8,uVar9);
  ppppuVar4 = local_f8;
  if (7 < local_e0) {
    ppppuVar4 = local_f8[0];
  }
  SendMessageW(*(HWND *)(param_1 + 0x2e0),0x14d,0xffffffffffffffff,(LPARAM)ppppuVar4);
  FUN_140002a40(local_f8);
  return 1;
}


=== FUN_140004e70 140004e70

void FUN_140004e70(longlong param_1)

{
  longlong lVar1;
  
  lVar1 = FUN_1400fecd8(param_1,1099,0xf0,0,0);
  FUN_1400fe800(param_1 + 0x2a0,lVar1 != 0);
  FUN_1400fe800(param_1 + 0x1b0,lVar1 != 0);
  return;
}


=== FUN_140005220 140005220

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140005220(longlong param_1)

{
  int *piVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  longlong lVar5;
  longlong *plVar6;
  undefined1 auStack_48 [32];
  undefined8 local_28;
  longlong local_18;
  ulonglong local_10;
  
  local_10 = DAT_1403f19c0 ^ (ulonglong)auStack_48;
  iVar4 = 0;
  local_28 = 0;
  lVar5 = FUN_1400fecd8(param_1,1099,0xf0,0);
  if (lVar5 == 0) {
    local_28 = 0;
    lVar5 = FUN_1400fecd8(param_1,0x44c,0xf0,0);
    if (lVar5 == 0) {
      local_28 = 0;
      lVar5 = FUN_1400fecd8(param_1,0x44d,0xf0,0);
      if (lVar5 != 0) {
        *(undefined4 *)(param_1 + 0x1a8) = 0;
      }
    }
    else {
      *(undefined4 *)(param_1 + 0x1a8) = 0x7fffffff;
    }
  }
  else {
    local_18 = 0;
    plVar6 = (longlong *)FUN_140101490();
    if (plVar6 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
      FUN_140005e10(0x80004005);
    }
    local_18 = (**(code **)(*plVar6 + 0x18))(plVar6);
    local_18 = local_18 + 0x18;
    FUN_1400f634c(param_1 + 0x1b0,&local_18);
    iVar2 = FUN_1402a8c84(local_18);
    if (iVar2 < 1) {
      iVar2 = 0;
    }
    else {
      iVar2 = FUN_1402a8c84(local_18);
    }
    FUN_1400f634c(param_1 + 0x2a0,&local_18);
    iVar3 = FUN_1402a8c84(local_18);
    if (0 < iVar3) {
      iVar4 = FUN_1402a8c84(local_18);
    }
    *(int *)(param_1 + 0x1a8) = (iVar2 * 0x780) / iVar4;
    LOCK();
    piVar1 = (int *)(local_18 + -8);
    iVar4 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar4 < 2) {
      (**(code **)(**(longlong **)(local_18 + -0x18) + 8))();
    }
  }
  FUN_1400ffd50(param_1);
  return;
}


=== FUN_140004e10 140004e10

void FUN_140004e10(longlong param_1,undefined8 param_2)

{
  FUN_140102178(param_2,0x3ec,param_1 + 0x1b0);
  FUN_140102178(param_2,0x3ed,param_1 + 0x2a0);
  return;
}


