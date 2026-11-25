=== thunk_FUN_1400f5620 140004c30

void thunk_FUN_1400f5620(undefined8 param_1)

{
  longlong lVar1;
  
  lVar1 = FUN_1401a6c64(&DAT_140403654,FUN_1400f554c);
  if (lVar1 == 0) {
                    /* WARNING: Subroutine does not return */
    FUN_140101110();
  }
  (*(code *)PTR__guard_dispatch_icall_1402e8838)
            (param_1,*(undefined4 *)(lVar1 + 0xa0),*(undefined8 *)(lVar1 + 0xa8),
             *(undefined8 *)(lVar1 + 0xb0));
  return;
}


=== FUN_1400b1270 1400b1270

undefined8 FUN_1400b1270(longlong param_1)

{
  return *(undefined8 *)(param_1 + 0x128);
}


=== FUN_140005440 140005440

void FUN_140005440(undefined8 param_1,undefined2 param_2)

{
  FUN_1400ff228(param_1,param_2);
  return;
}


=== FUN_140005450 140005450

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

longlong * FUN_140005450(longlong *param_1,uint param_2)

{
  ulonglong uVar1;
  longlong lVar2;
  ulonglong uVar3;
  ulonglong uVar4;
  short *psVar5;
  short *psVar6;
  undefined1 auStack_88 [32];
  longlong *local_68 [6];
  short local_32 [2];
  short local_2e [3];
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_88;
  psVar6 = local_2e;
  uVar3 = (ulonglong)param_2;
  if ((int)param_2 < 0) {
    uVar3 = (ulonglong)-param_2;
    do {
      psVar5 = psVar6;
      psVar6 = psVar5 + -1;
      uVar4 = uVar3 / 10;
      *psVar6 = (short)uVar3 + (short)((uint)(ushort)((short)uVar4 << 2) + (int)uVar4) * -2 + 0x30;
      uVar3 = uVar4;
    } while ((int)uVar4 != 0);
    psVar6 = psVar5 + -2;
    *psVar6 = 0x2d;
  }
  else {
    do {
      psVar6 = psVar6 + -1;
      uVar4 = uVar3 / 10;
      *psVar6 = (short)uVar3 + (short)((uint)(ushort)((short)uVar4 << 2) + (int)uVar4) * -2 + 0x30;
      uVar3 = uVar4;
    } while ((int)uVar4 != 0);
  }
  *param_1 = 0;
  param_1[1] = 0;
  param_1[2] = 0;
  param_1[3] = 0;
  if (psVar6 == local_2e) {
    param_1[2] = 0;
    param_1[3] = 7;
    *(undefined2 *)param_1 = 0;
  }
  else {
    uVar3 = (longlong)local_2e - (longlong)psVar6 >> 1;
    local_68[0] = param_1;
    if (0x7ffffffffffffffe < uVar3) {
                    /* WARNING: Subroutine does not return */
      FUN_140002600();
    }
    if (uVar3 < 8) {
      param_1[2] = uVar3;
      param_1[3] = 7;
      FUN_1402d2760(param_1,psVar6,uVar3 * 2);
      *(undefined2 *)(uVar3 * 2 + (longlong)param_1) = 0;
    }
    else {
      uVar1 = uVar3 | 7;
      uVar4 = 0x7ffffffffffffffe;
      if ((uVar1 < 0x7fffffffffffffff) && (uVar4 = uVar1, uVar1 < 10)) {
        uVar4 = 10;
      }
      local_68[0] = (longlong *)(uVar4 + 1);
      lVar2 = FUN_140002760(param_1,local_68);
      param_1[2] = uVar3;
      *param_1 = lVar2;
      param_1[3] = uVar4;
      FUN_1402d2760(lVar2,psVar6,uVar3 * 2);
      *(undefined2 *)(uVar3 * 2 + lVar2) = 0;
    }
  }
  return param_1;
}


=== FUN_140102178 140102178

void FUN_140102178(longlong param_1,uint param_2,longlong param_3)

{
  longlong *plVar1;
  int iVar2;
  longlong lVar3;
  HWND pHVar4;
  longlong local_res18 [2];
  
  if (*(longlong *)(param_3 + 0x40) != 0) {
    return;
  }
  lVar3 = FUN_1400fe82c(param_3);
  if (lVar3 != 0) {
    return;
  }
  FUN_1401aa82c(param_1,param_2);
  plVar1 = (longlong *)(param_1 + 8);
  FUN_1400fe8b0(*plVar1,param_2,local_res18);
  lVar3 = *(longlong *)(*plVar1 + 0xd8);
  if ((lVar3 != 0) && (iVar2 = FUN_1401aa1cc(lVar3,local_res18[0]), iVar2 != 0)) {
    FUN_1401aa224(lVar3,local_res18[0],param_2 & 0xffff,param_3);
    return;
  }
  if (local_res18[0] != 0) {
    iVar2 = FUN_1400f99a4(param_3,local_res18[0]);
    if (iVar2 == 0) {
                    /* WARNING: Subroutine does not return */
      FUN_140101158();
    }
    if (local_res18[0] != 0) {
      lVar3 = *plVar1;
      pHVar4 = GetParent(*(HWND *)(param_3 + 0x40));
      if (*(HWND *)(lVar3 + 0x40) == pHVar4) {
        return;
      }
      param_2 = 0;
      goto LAB_140102261;
    }
  }
  lVar3 = FUN_1400fe95c(*plVar1,param_2);
  if (lVar3 == 0) {
    return;
  }
  lVar3 = *(longlong *)(param_1 + 8);
LAB_140102261:
  FUN_1400fe79c(param_3,lVar3,param_2);
  return;
}


