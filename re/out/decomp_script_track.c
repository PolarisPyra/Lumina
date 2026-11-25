=== FUN_1400934e0 1400934e0

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8
FUN_1400934e0(longlong *param_1,int param_2,int param_3,int param_4,float param_5,ulonglong param_6,
             longlong param_7)

{
  CSliderCtrl *this;
  int iVar1;
  int iVar2;
  undefined8 *puVar3;
  int iVar4;
  longlong lVar5;
  WPARAM WVar6;
  ulonglong uVar7;
  int local_50;
  int local_4c;
  int local_48;
  int local_44;
  
  lVar5 = param_1[1];
  if (lVar5 == 0) {
    return 0;
  }
  puVar3 = (undefined8 *)(lVar5 + 0x28);
  local_50 = (int)((float)param_2 * param_5);
  iVar1 = (int)((float)(param_2 - (int)((double)param_4 * _DAT_140398810)) * param_5);
  iVar2 = (int)((float)(param_3 + 0x22) * param_5);
  if (7 < *(ulonglong *)(lVar5 + 0x40)) {
    puVar3 = (undefined8 *)*puVar3;
  }
  lVar5 = 0;
  uVar7 = param_6;
  local_4c = (int)((float)param_3 * param_5);
  local_48 = iVar1;
  local_44 = iVar2;
  (**(code **)(param_1[2] + 0x2c8))(param_1 + 2,puVar3,0x50000200,&local_50,param_6,0,iVar2);
  WVar6 = 0;
  if (param_7 != 0) {
    WVar6 = *(WPARAM *)(param_7 + 8);
  }
  SendMessageW((HWND)param_1[10],0x30,WVar6,1);
  this = (CSliderCtrl *)(param_1 + 0x1f);
  iVar4 = (int)((float)(param_4 + param_2 + -0x1e) * param_5);
  local_50 = iVar1;
  local_4c = (int)((float)param_3 * param_5);
  local_48 = iVar4;
  local_44 = iVar2;
  (**(code **)(*(longlong *)this + 0x2c8))
            (this,0x50010001,&local_50,param_6,uVar7 & 0xffffffff00000000);
  CSliderCtrl::SetRange
            (this,*(int *)(*(longlong *)(param_1[1] + 0x48) + 4),
             *(int *)(*(longlong *)(param_1[1] + 0x48) + 8),0);
  SendMessageW((HWND)param_1[0x27],0x405,1,(longlong)**(int **)(param_1[1] + 0x48));
  local_4c = (int)((float)(param_3 + 8) * param_5);
  local_48 = (int)((float)(param_4 + param_2) * param_5);
  local_44 = (int)((float)(param_3 + 0x1a) * param_5);
  local_50 = iVar4;
  (**(code **)(param_1[0x3c] + 0x2c8))(param_1 + 0x3c,&DAT_14034796c,0x50001201,&local_50,param_6,0)
  ;
  WVar6 = 0;
  if (param_7 != 0) {
    WVar6 = *(WPARAM *)(param_7 + 8);
  }
  SendMessageW((HWND)param_1[0x44],0x30,WVar6,1);
  if (this != (CSliderCtrl *)0x0) {
    lVar5 = param_1[0x27];
  }
  (**(code **)(*param_1 + 8))(param_1,0x114,lVar5);
  return 0x22;
}


=== FUN_140093780 140093780

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_140093780(longlong param_1,int param_2,longlong param_3)

{
  longlong lVar1;
  double dVar2;
  longlong lVar3;
  LRESULT LVar4;
  longlong lVar5;
  ulonglong uVar6;
  undefined8 *puVar7;
  undefined1 auStack_78 [32];
  uint local_58;
  undefined4 uStack_54;
  undefined8 local_48;
  ulonglong uStack_40;
  undefined8 local_30;
  undefined8 uStack_28;
  undefined8 local_20;
  ulonglong uStack_18;
  ulonglong local_10;
  
  local_10 = DAT_1403f19c0 ^ (ulonglong)auStack_78;
  if ((((*(longlong *)(param_1 + 8) == 0) || (param_2 != 0x114)) || (param_1 + 0x1e0 == 0)) ||
     (*(longlong *)(param_1 + 0x220) == 0)) {
    return 0;
  }
  if (param_1 == -0xf8) {
    lVar3 = 0;
  }
  else {
    lVar3 = *(longlong *)(param_1 + 0x138);
  }
  if (param_3 != lVar3) {
    return 0;
  }
  uStack_28 = 0;
  local_20 = 0;
  uStack_18 = 7;
  local_30 = (undefined8 *)0x0;
  if (*(char *)(*(longlong *)(*(longlong *)(param_1 + 8) + 0x48) + 0xc) == '\0') {
    uVar6 = SendMessageW(*(HWND *)(param_1 + 0x138),0x400,0,0);
    FUN_140005450(&local_58,uVar6 & 0xffffffff);
    if (uStack_18 < 8) goto LAB_140093891;
    lVar3 = uStack_18 * 2;
    if (0xfff < lVar3 + 2U) {
      lVar1 = *(longlong *)((longlong)local_30 + -8);
      lVar5 = (longlong)local_30 - lVar1;
      goto joined_r0x000140093928;
    }
  }
  else {
    LVar4 = SendMessageW(*(HWND *)(param_1 + 0x138),0x400,0,0);
    dVar2 = (double)FUN_1402cf360((int)DAT_140398698,(double)(int)LVar4);
    FUN_140005450(&local_58,(int)dVar2);
    if (uStack_18 < 8) goto LAB_140093891;
    lVar3 = uStack_18 * 2;
    if (0xfff < lVar3 + 2U) {
      lVar1 = *(longlong *)((longlong)local_30 + -8);
      lVar5 = (longlong)local_30 - lVar1;
joined_r0x000140093928:
      if (0x1f < lVar5 - 8U) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(lVar1,lVar3 + 0x29);
      }
    }
  }
  FUN_140004c40();
LAB_140093891:
  local_30 = (undefined8 *)CONCAT44(uStack_54,local_58);
  local_20 = local_48;
  uStack_18 = uStack_40;
  local_48 = 0;
  uStack_40 = 7;
  local_58 = local_58 & 0xffff0000;
  FUN_140002a40(&local_58);
  puVar7 = &local_30;
  if (7 < uStack_18) {
    puVar7 = local_30;
  }
  FUN_1400fee54(param_1 + 0x1e0,puVar7);
  FUN_140002a40(&local_30);
  return 1;
}


=== FUN_140093960 140093960

ulonglong FUN_140093960(longlong param_1)

{
  LRESULT LVar1;
  ulonglong uVar2;
  double dVar3;
  
  if (*(longlong *)(param_1 + 8) == 0) {
    return 0;
  }
  if (*(char *)(*(longlong *)(*(longlong *)(param_1 + 8) + 0x48) + 0xc) == '\0') {
                    /* WARNING: Could not recover jumptable at 0x0001400939b6. Too many branches */
                    /* WARNING: Treating indirect jump as call */
    uVar2 = SendMessageW(*(HWND *)(param_1 + 0x138),0x400,0,0);
    return uVar2;
  }
  LVar1 = SendMessageW(*(HWND *)(param_1 + 0x138),0x400,0,0);
  dVar3 = (double)FUN_1402cf360(DAT_140398698,(double)(int)LVar1);
  return (ulonglong)(uint)(int)dVar3;
}


