===  * -  @ FUN_1400e89a0 1400e89a0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Removing unreachable block (ram,0x0001400e89f1) */

void FUN_1400e89a0(longlong *param_1)

{
  int *piVar1;
  longlong lVar2;
  int iVar3;
  longlong *plVar4;
  wchar_t *pwVar5;
  undefined8 uVar6;
  undefined1 auStack_38 [32];
  longlong local_18;
  ulonglong local_10;
  
  local_10 = DAT_1403f19c0 ^ (ulonglong)auStack_38;
  plVar4 = (longlong *)FUN_140101490();
  if (plVar4 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  local_18 = (**(code **)(*plVar4 + 0x18))(plVar4);
  local_18 = local_18 + 0x18;
  FUN_140005a10(&local_18,&DAT_14034796c,0);
  plVar4 = (longlong *)(**(code **)(*param_1 + 0x2d8))(param_1);
  if (plVar4 != (longlong *)0x0) {
    FUN_1400c2e00(&local_18,plVar4[8],*(undefined4 *)(plVar4[8] + -0x10));
    iVar3 = (**(code **)(*plVar4 + 0xc0))(plVar4);
    if (iVar3 == 0) {
      uVar6 = 3;
      pwVar5 = L" - ";
    }
    else {
      uVar6 = 5;
      pwVar5 = L" * - ";
    }
    FUN_1400c2e00(&local_18,pwVar5,uVar6);
  }
  FUN_1400c2e00(&local_18,L"Margrete 1.9.3",0xe);
  lVar2 = local_18;
  FUN_1400fee54(param_1,local_18);
  LOCK();
  piVar1 = (int *)(lVar2 + -8);
  iVar3 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar3 < 2) {
    (**(code **)(**(longlong **)(lVar2 + -0x18) + 8))();
  }
  return;
}


