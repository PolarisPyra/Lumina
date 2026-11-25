=== FUN_140042330 140042330

undefined8 FUN_140042330(longlong param_1)

{
  int *piVar1;
  int iVar2;
  LPARAM *pLVar3;
  undefined8 *puVar4;
  longlong local_res8;
  
  FUN_140092700();
  SendMessageW(*(HWND *)(param_1 + 0x2c8),0x46f,1,0x10);
  SendMessageW(*(HWND *)(param_1 + 0x2c8),0x467,0,(ulonglong)DAT_1404066ec);
  SendMessageW(*(HWND *)(param_1 + 0x3b8),0xf1,(ulonglong)DAT_1404066f0,0);
  SendMessageW(*(HWND *)(param_1 + 0x4a8),0xf1,(ulonglong)DAT_1404066f1,0);
  SendMessageW(*(HWND *)(param_1 + 0x680),0xf1,(ulonglong)DAT_140406702,0);
  puVar4 = &DAT_140406708;
  if (7 < DAT_140406720) {
    puVar4 = DAT_140406708;
  }
  FUN_1400fee54(param_1 + 0x558,puVar4);
  SendMessageW(*(HWND *)(param_1 + 0x770),0xf1,(ulonglong)DAT_140406703,0);
  pLVar3 = (LPARAM *)FUN_1400c0ae0();
  SendMessageW(*(HWND *)(param_1 + 0x860),0x143,0,*pLVar3);
  LOCK();
  piVar1 = (int *)(local_res8 + -8);
  iVar2 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar2 < 2) {
    (**(code **)(**(longlong **)(local_res8 + -0x18) + 8))();
  }
  pLVar3 = (LPARAM *)FUN_1400c0ae0();
  SendMessageW(*(HWND *)(param_1 + 0x860),0x143,0,*pLVar3);
  LOCK();
  piVar1 = (int *)(local_res8 + -8);
  iVar2 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar2 < 2) {
    (**(code **)(**(longlong **)(local_res8 + -0x18) + 8))();
  }
  pLVar3 = (LPARAM *)FUN_1400c0ae0();
  SendMessageW(*(HWND *)(param_1 + 0x860),0x143,0,*pLVar3);
  LOCK();
  piVar1 = (int *)(local_res8 + -8);
  iVar2 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar2 < 2) {
    (**(code **)(**(longlong **)(local_res8 + -0x18) + 8))();
  }
  SendMessageW(*(HWND *)(param_1 + 0x860),0x14e,(longlong)DAT_140406704,0);
  return 1;
}


=== FUN_140042520 140042520

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_140042520(longlong param_1)

{
  int *piVar1;
  int iVar2;
  uint uVar3;
  LRESULT LVar4;
  longlong *plVar5;
  longlong lVar6;
  undefined1 auStack_38 [32];
  longlong local_18;
  ulonglong local_10;
  
  local_10 = DAT_1403f19c0 ^ (ulonglong)auStack_38;
  uVar3 = FUN_1400fe8f4(param_1,0x3f9,0,1);
  if (1 < uVar3) {
    uVar3 = FUN_1400fe8f4(param_1,0x3f9,0,1);
    if (0xf < uVar3) {
      _DAT_1404066ec = 0x10;
      goto LAB_1400425be;
    }
  }
  uVar3 = FUN_1400fe8f4(param_1,0x3f9,0,1);
  if (uVar3 < 2) {
    _DAT_1404066ec = 1;
  }
  else {
    _DAT_1404066ec = FUN_1400fe8f4(param_1,0x3f9,0,1);
  }
LAB_1400425be:
  LVar4 = SendMessageW(*(HWND *)(param_1 + 0x3b8),0xf0,0,0);
  DAT_1404066f0 = (int)LVar4 != 0;
  LVar4 = SendMessageW(*(HWND *)(param_1 + 0x4a8),0xf0,0,0);
  DAT_1404066f1 = (int)LVar4 != 0;
  LVar4 = SendMessageW(*(HWND *)(param_1 + 0x680),0xf0,0,0);
  DAT_140406702 = (int)LVar4 != 0;
  LVar4 = SendMessageW(*(HWND *)(param_1 + 0x770),0xf0,0,0);
  DAT_140406703 = (int)LVar4 != 0;
  LVar4 = SendMessageW(*(HWND *)(param_1 + 0x860),0x147,0,0);
  local_18 = 0;
  DAT_140406704 = (int)LVar4;
  plVar5 = (longlong *)FUN_140101490();
  if (plVar5 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  local_18 = (**(code **)(*plVar5 + 0x18))(plVar5);
  local_18 = local_18 + 0x18;
  FUN_1400f634c(param_1 + 0x558,&local_18);
  lVar6 = -1;
  do {
    lVar6 = lVar6 + 1;
  } while (*(short *)(local_18 + lVar6 * 2) != 0);
  FUN_14000cf80(&DAT_140406708);
  LOCK();
  piVar1 = (int *)(local_18 + -8);
  iVar2 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar2 < 2) {
    (**(code **)(**(longlong **)(local_18 + -0x18) + 8))();
  }
  _guard_check_icall(param_1);
  return;
}


=== FUN_140004050 140004050

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 * FUN_140004050(undefined1 *param_1,undefined8 *param_2)

{
  undefined8 *puVar1;
  longlong lVar2;
  undefined1 auStack_168 [32];
  uint local_148;
  uint local_140;
  uint local_138;
  uint local_130;
  uint local_128;
  uint local_120;
  uint local_118;
  uint local_110;
  uint local_108;
  uint local_100;
  uint local_f8;
  uint local_f0;
  uint local_e8;
  uint local_e0;
  uint local_d8;
  undefined1 *local_c8;
  undefined8 *local_b8;
  undefined8 *local_b0;
  short local_a8 [48];
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_168;
  local_d8 = (uint)(byte)param_1[0xf];
  local_e0 = (uint)(byte)param_1[0xe];
  local_a8[0] = 0;
  local_a8[1] = 0;
  local_a8[2] = 0;
  local_a8[3] = 0;
  local_a8[4] = 0;
  local_a8[5] = 0;
  local_a8[6] = 0;
  local_a8[7] = 0;
  local_a8[8] = 0;
  local_a8[9] = 0;
  local_a8[10] = 0;
  local_a8[0xb] = 0;
  local_a8[0xc] = 0;
  local_a8[0xd] = 0;
  local_a8[0xe] = 0;
  local_a8[0xf] = 0;
  local_a8[0x10] = 0;
  local_a8[0x11] = 0;
  local_a8[0x12] = 0;
  local_a8[0x13] = 0;
  local_a8[0x14] = 0;
  local_a8[0x15] = 0;
  local_a8[0x16] = 0;
  local_a8[0x17] = 0;
  local_e8 = (uint)(byte)param_1[0xd];
  local_f0 = (uint)(byte)param_1[0xc];
  local_f8 = (uint)(byte)param_1[0xb];
  local_a8[0x18] = 0;
  local_a8[0x19] = 0;
  local_a8[0x1a] = 0;
  local_a8[0x1b] = 0;
  local_a8[0x1c] = 0;
  local_a8[0x1d] = 0;
  local_a8[0x1e] = 0;
  local_a8[0x1f] = 0;
  local_a8[0x20] = 0;
  local_a8[0x21] = 0;
  local_a8[0x22] = 0;
  local_a8[0x23] = 0;
  local_a8[0x24] = 0;
  local_a8[0x25] = 0;
  local_a8[0x26] = 0;
  local_a8[0x27] = 0;
  local_a8[0x28] = 0;
  local_a8[0x29] = 0;
  local_a8[0x2a] = 0;
  local_a8[0x2b] = 0;
  local_a8[0x2c] = 0;
  local_a8[0x2d] = 0;
  local_a8[0x2e] = 0;
  local_a8[0x2f] = 0;
  local_100 = (uint)(byte)param_1[10];
  local_108 = (uint)(byte)param_1[9];
  local_110 = (uint)(byte)param_1[8];
  local_118 = (uint)(byte)param_1[7];
  local_120 = (uint)(byte)param_1[6];
  local_128 = (uint)(byte)param_1[5];
  local_130 = (uint)(byte)param_1[4];
  local_138 = (uint)(byte)param_1[3];
  local_140 = (uint)(byte)param_1[2];
  local_148 = (uint)(byte)param_1[1];
  local_c8 = param_1;
  local_b8 = param_2;
  local_b0 = param_2;
  FUN_140004260(local_a8,0x30,L"%02X%02X%02X%02X%02X%02X%02X%02X%02X%02X%02X%02X%02X%02X%02X%02X",
                *param_1);
  puVar1 = local_b8;
  lVar2 = -1;
  *local_b8 = 0;
  local_b8[1] = 0;
  local_b8[2] = 0;
  local_b8[3] = 0;
  do {
    lVar2 = lVar2 + 1;
  } while (local_a8[lVar2] != 0);
  FUN_140003b50(local_b8,local_a8);
  return puVar1;
}


