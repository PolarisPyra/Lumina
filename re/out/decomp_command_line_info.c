=== FUN_1400bcac0 1400bcac0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400bcac0(longlong param_1,wchar_t *param_2,int param_3)

{
  int *piVar1;
  int iVar2;
  undefined4 uVar3;
  longlong *plVar4;
  longlong lVar5;
  undefined1 auStack_68 [32];
  longlong local_48;
  longlong local_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  FUN_140167bc0();
  if (param_3 == 0) {
    return;
  }
  iVar2 = lstrlenW(*(LPCWSTR *)(param_1 + 0x48));
  iVar2 = _wcsnicmp(param_2,*(wchar_t **)(param_1 + 0x48),(longlong)iVar2);
  if (iVar2 != 0) {
    iVar2 = lstrlenW(*(LPCWSTR *)(param_1 + 0x50));
    iVar2 = _wcsnicmp(param_2,*(wchar_t **)(param_1 + 0x50),(longlong)iVar2);
    if (iVar2 != 0) {
      return;
    }
    plVar4 = (longlong *)FUN_140101490();
    if (plVar4 == (longlong *)0x0) goto LAB_1400bcce2;
    local_40 = (**(code **)(*plVar4 + 0x18))(plVar4);
    local_40 = local_40 + 0x18;
    if (param_2 == (wchar_t *)0x0) {
      lVar5 = 0;
LAB_1400bcc51:
      FUN_140005a10(&local_40,param_2,lVar5);
    }
    else {
      if ((wchar_t *)0xffff < param_2) {
        lVar5 = -1;
        do {
          lVar5 = lVar5 + 1;
        } while (param_2[lVar5] != L'\0');
        goto LAB_1400bcc51;
      }
      FUN_140005890(&local_40,(ulonglong)param_2 & 0xffff);
    }
    *(undefined1 *)(param_1 + 0x58) = 1;
    iVar2 = lstrlenW(*(LPCWSTR *)(param_1 + 0x50));
    lVar5 = local_40;
    FUN_14009d190(&local_40,&local_48,iVar2,*(int *)(local_40 + -0x10) - iVar2);
    uVar3 = FUN_1402a8c84(local_48);
    *(undefined4 *)(param_1 + 0x5c) = uVar3;
    LOCK();
    piVar1 = (int *)(local_48 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_48 + -0x18) + 8))();
    }
    goto LAB_1400bccb5;
  }
  plVar4 = (longlong *)FUN_140101490();
  if (plVar4 == (longlong *)0x0) {
LAB_1400bcce2:
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  local_40 = (**(code **)(*plVar4 + 0x18))(plVar4);
  local_40 = local_40 + 0x18;
  if (param_2 == (wchar_t *)0x0) {
    lVar5 = 0;
LAB_1400bcb70:
    FUN_140005a10(&local_40,param_2,lVar5);
  }
  else {
    if ((wchar_t *)0xffff < param_2) {
      lVar5 = -1;
      do {
        lVar5 = lVar5 + 1;
      } while (param_2[lVar5] != L'\0');
      goto LAB_1400bcb70;
    }
    FUN_140005890(&local_40,(ulonglong)param_2 & 0xffff);
  }
  *(undefined1 *)(param_1 + 0x60) = 1;
  iVar2 = lstrlenW(*(LPCWSTR *)(param_1 + 0x48));
  lVar5 = local_40;
  FUN_14009d190(&local_40,&local_48,iVar2,*(int *)(local_40 + -0x10) - iVar2);
  uVar3 = FUN_1402a8c84(local_48);
  *(undefined4 *)(param_1 + 100) = uVar3;
  LOCK();
  piVar1 = (int *)(local_48 + -8);
  iVar2 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar2 < 2) {
    (**(code **)(**(longlong **)(local_48 + -0x18) + 8))();
  }
LAB_1400bccb5:
  LOCK();
  piVar1 = (int *)(lVar5 + -8);
  iVar2 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar2 < 2) {
    (**(code **)(**(longlong **)(lVar5 + -0x18) + 8))();
  }
  return;
}


