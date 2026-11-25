=== FUN_14002bff0 14002bff0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14002bff0(longlong param_1)

{
  BOOL BVar1;
  int iVar2;
  HWND pHVar3;
  CWnd *pCVar4;
  int iVar5;
  undefined1 auStack_78 [32];
  int local_58;
  undefined4 local_50;
  tagRECT local_48;
  tagRECT local_38;
  tagRECT local_28;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_78;
  FUN_1400f5620();
  pHVar3 = (HWND)0x0;
  if (param_1 != -0x388) {
    pHVar3 = *(HWND *)(param_1 + 0x3c8);
  }
  BVar1 = IsWindow(pHVar3);
  if (BVar1 != 0) {
    local_48.left = 0;
    local_48.top = 0;
    local_48.right = 0;
    local_48.bottom = 0;
    local_28.left = 0;
    local_28.top = 0;
    local_28.right = 0;
    local_28.bottom = 0;
    local_38.left = 0;
    local_38.top = 0;
    local_38.right = 0;
    local_38.bottom = 0;
    GetClientRect(*(HWND *)(param_1 + 0x40),&local_28);
    GetWindowRect(*(HWND *)(param_1 + 0x3c8),&local_38);
    pHVar3 = GetDesktopWindow();
    pCVar4 = CWnd::FromHandle(pHVar3);
    MapWindowPoints(*(HWND *)(pCVar4 + 0x40),*(HWND *)(param_1 + 0x40),(LPPOINT)&local_38,2);
    local_58 = local_28.bottom - local_38.top;
    local_50 = 1;
    FUN_1400feba4(param_1 + 0x650,(ulonglong)(uint)local_38.left,local_38.top,
                  local_28.right - local_38.left);
    GetWindowRect(*(HWND *)(param_1 + 0x1e8),&local_48);
    pHVar3 = GetDesktopWindow();
    pCVar4 = CWnd::FromHandle(pHVar3);
    MapWindowPoints(*(HWND *)(pCVar4 + 0x40),*(HWND *)(param_1 + 0x40),(LPPOINT)&local_48,2);
    iVar5 = local_48.right - local_48.left;
    iVar2 = local_28.right - *(int *)(param_1 + 0x778);
    local_48.right = iVar2;
    local_58 = local_48.bottom - local_48.top;
    local_50 = 1;
    local_48.left = iVar2 - iVar5;
    FUN_1400feba4(param_1 + 0x1a8);
  }
  return;
}


=== 14002c320 <no function>
