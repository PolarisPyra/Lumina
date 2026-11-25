=== FUN_1400dd7b0 1400dd7b0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400dd7b0(longlong param_1)

{
  undefined1 auStack_48 [32];
  tagRECT local_28;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_48;
  local_28.left = 0;
  local_28.top = 0;
  local_28.right = 0;
  local_28.bottom = 0;
  GetClientRect(*(HWND *)(param_1 + 0x40),&local_28);
  *(int *)(*(longlong *)(param_1 + 0xf8) + 0x20) =
       (int)((float)(local_28.right - local_28.left) * *(float *)(param_1 + 0x3d8));
  *(int *)(*(longlong *)(param_1 + 0xf8) + 0x24) =
       (int)((float)(local_28.bottom - local_28.top) * *(float *)(param_1 + 0x3dc));
  FUN_14000d380(param_1 + 0x108,&DAT_1404067a8);
  return 1;
}


=== FUN_1400dd860 1400dd860

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400dd860(longlong param_1)

{
  undefined8 uVar1;
  bool bVar2;
  undefined1 auStack_38 [32];
  float local_18;
  float local_14;
  ulonglong local_10;
  
  local_10 = DAT_1403f19c0 ^ (ulonglong)auStack_38;
  uVar1 = OnCreate();
  if ((int)uVar1 == -1) {
    return uVar1;
  }
  FUN_1400f5994(param_1,1,0);
  uVar1 = FUN_1400f605c(param_1);
  FUN_140106a1c(uVar1,&local_18);
  local_14 = DAT_1403987c8 / local_14;
  *(float *)(param_1 + 0x3d8) = DAT_1403987c8 / local_18;
  *(float *)(param_1 + 0x3dc) = local_14;
  bVar2 = DAT_140406751 == '\0';
  uVar1 = FUN_1400f605c(param_1);
  FUN_140106e58(uVar1,bVar2);
  uVar1 = FUN_1400f605c(param_1);
  *(undefined8 *)(param_1 + 0x130) = uVar1;
  FUN_140019af0(param_1 + 0x108);
  return 0;
}


=== FUN_1400dd940 1400dd940

void FUN_1400dd940(longlong param_1,undefined8 param_2,int param_3,int param_4)

{
  FUN_1400f5620();
  *(int *)(*(longlong *)(param_1 + 0xf8) + 0x20) =
       (int)((float)param_3 * *(float *)(param_1 + 0x3d8));
  *(int *)(*(longlong *)(param_1 + 0xf8) + 0x24) =
       (int)((float)param_4 * *(float *)(param_1 + 0x3d8));
  return;
}


