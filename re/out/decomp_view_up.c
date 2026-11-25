=== FUN_1400b0b20 1400b0b20

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400b0b20(longlong param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  undefined1 auStack_98 [32];
  undefined1 local_78 [88];
  longlong *local_20;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_98;
  if (*(longlong *)(param_1 + 0xe8) != 0) {
    if ((*(char *)(*(longlong *)(param_1 + 0xf0) + 0x138) != '\0') &&
       (FUN_1400afb30(param_1,local_78), local_20 != (longlong *)0x0)) {
      LOCK();
      plVar1 = local_20 + 1;
      lVar4 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*local_20)(local_20);
        LOCK();
        piVar2 = (int *)((longlong)local_20 + 0xc);
        iVar3 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*local_20 + 8))(local_20);
        }
      }
    }
    FUN_1400cfeb0(*(undefined8 *)(param_1 + 0xe8));
  }
  ReleaseCapture();
  *(undefined1 *)(*(longlong *)(param_1 + 0xf0) + 0x138) = 0;
  *(undefined4 *)(*(longlong *)(param_1 + 0xf0) + 0x13c) = 0;
  return;
}


