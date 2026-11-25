=== FUN_1402ad1bc 1402ad1bc

void FUN_1402ad1bc(undefined8 param_1)

{
  common_atof_l<>(param_1,0);
  return;
}


=== FUN_1402ad80c 1402ad80c

undefined4 FUN_1402ad80c(double param_1,double param_2)

{
  undefined4 uVar1;
  
  if ((NAN(param_1)) ||
     ((uVar1 = SUB84(param_1,0), param_2 <= param_1 &&
      ((param_1 != param_2 || (-1 < (longlong)param_1)))))) {
    uVar1 = SUB84(param_2,0);
  }
  return uVar1;
}


=== FUN_1402ad848 1402ad848

undefined4 FUN_1402ad848(double param_1,double param_2)

{
  undefined4 uVar1;
  
  uVar1 = SUB84(param_1,0);
  if ((NAN(param_1)) ||
     ((!NAN(param_2) && !NAN(param_2) &&
      ((param_1 < param_2 || ((param_1 == param_2 && ((longlong)param_1 < 0)))))))) {
    uVar1 = SUB84(param_2,0);
  }
  return uVar1;
}


=== FUN_1402a8c84 1402a8c84

undefined4 FUN_1402a8c84(undefined8 param_1)

{
  undefined4 uVar1;
  longlong lVar2;
  undefined8 local_58;
  undefined8 local_50;
  longlong local_48 [2];
  undefined1 local_38;
  undefined4 local_30;
  undefined4 uStack_2c;
  undefined4 uStack_28;
  undefined4 uStack_24;
  char local_20;
  undefined4 local_1c;
  char local_18;
  undefined4 local_14;
  char local_10;
  
  local_48[0] = 0;
  local_20 = DAT_140405bc4 == 0;
  local_38 = 0;
  local_18 = '\0';
  local_10 = '\0';
  if ((bool)local_20) {
    local_30 = PTR_PTR_1403f1da8._0_4_;
    uStack_2c = PTR_PTR_1403f1da8._4_4_;
    uStack_28 = PTR_DAT_1403f1db0._0_4_;
    uStack_24 = PTR_DAT_1403f1db0._4_4_;
  }
  local_50 = 0;
  local_58 = param_1;
  uVar1 = FUN_1402a7cec(local_48,&local_58,10,1);
  if (local_20 == '\x02') {
    *(uint *)(local_48[0] + 0x3a8) = *(uint *)(local_48[0] + 0x3a8) & 0xfffffffd;
  }
  if (local_18 != '\0') {
    lVar2 = FUN_1402a2928(local_48);
    *(undefined4 *)(lVar2 + 0x20) = local_1c;
  }
  if (local_10 != '\0') {
    lVar2 = FUN_1402a2928(local_48);
    *(undefined4 *)(lVar2 + 0x24) = local_14;
  }
  return uVar1;
}


=== FUN_1400c0ae0 1400c0ae0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Removing unreachable block (ram,0x0001400c0b65) */

longlong * FUN_1400c0ae0(undefined8 param_1,longlong *param_2,undefined4 param_3)

{
  int *piVar1;
  int iVar2;
  longlong *plVar3;
  longlong lVar4;
  longlong lVar5;
  undefined1 auStack_48 [40];
  longlong *local_20;
  longlong local_18;
  ulonglong local_10;
  
  local_10 = DAT_1403f19c0 ^ (ulonglong)auStack_48;
  local_20 = param_2;
  plVar3 = (longlong *)FUN_140101490();
  if (plVar3 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  local_18 = (**(code **)(*plVar3 + 0x18))(plVar3);
  local_18 = local_18 + 0x18;
  iVar2 = FUN_140005890(&local_18,param_3);
  lVar4 = local_18;
  if (iVar2 == 0) {
    plVar3 = (longlong *)FUN_140101490();
    if (plVar3 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
      FUN_140005e10(0x80004005);
    }
    lVar4 = (**(code **)(*plVar3 + 0x18))(plVar3);
    *param_2 = lVar4 + 0x18;
    FUN_140005a10(param_2,&DAT_14034796c,0);
    LOCK();
    piVar1 = (int *)(local_18 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_18 + -0x18) + 8))();
    }
  }
  else {
    lVar5 = FUN_140008cf0(local_18 + -0x18);
    *param_2 = lVar5 + 0x18;
    LOCK();
    piVar1 = (int *)(lVar4 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(lVar4 + -0x18) + 8))(*(longlong **)(lVar4 + -0x18),lVar4 + -0x18)
      ;
    }
  }
  return param_2;
}


