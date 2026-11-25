=== FUN_14003f1c0 14003f1c0

void FUN_14003f1c0(longlong param_1,longlong param_2,undefined8 *param_3)

{
  longlong *plVar1;
  longlong lVar2;
  
  if (((((*(byte *)(param_2 + 0x28) & 8) == 0) || ((*(byte *)(param_2 + 0x24) & 2) != 0)) ||
      ((*(byte *)(param_2 + 0x20) & 2) == 0)) || (*(int *)(param_2 + 0x18) < 0)) {
    *param_3 = 0;
    return;
  }
  lVar2 = (longlong)*(int *)(param_2 + 0x18) * 0xb0 + DAT_140406908;
  plVar1 = (longlong *)(lVar2 + 0x20);
  if (7 < *(ulonglong *)(lVar2 + 0x38)) {
    plVar1 = (longlong *)*plVar1;
  }
  FUN_1400fee54(param_1 + 0x380,plVar1);
  plVar1 = (longlong *)(lVar2 + 0x40);
  if (7 < *(ulonglong *)(lVar2 + 0x58)) {
    plVar1 = (longlong *)*plVar1;
  }
  FUN_1400fee54(param_1 + 0x468,plVar1);
  plVar1 = (longlong *)(lVar2 + 0x60);
  if (7 < *(ulonglong *)(lVar2 + 0x78)) {
    plVar1 = (longlong *)*plVar1;
  }
  FUN_1400fee54(param_1 + 0x550,plVar1);
  *param_3 = 0;
  return;
}


=== FUN_14003f280 14003f280

undefined8 FUN_14003f280(longlong param_1)

{
  ulonglong uVar1;
  int iVar2;
  longlong lVar3;
  wchar_t *pwVar4;
  
  FUN_1400ffcbc();
  if (*(char *)(param_1 + 400) != '\0') {
    FUN_14008f360(*(undefined8 *)(param_1 + 0x198));
  }
  FUN_14008e200(param_1);
  uVar1 = SendMessageW(*(HWND *)(param_1 + 0x1e8),0x1037,0,0);
  SendMessageW(*(HWND *)(param_1 + 0x1e8),0x1036,0,uVar1 & 0xffffffff | 0x24);
  CListCtrl::InsertColumn((CListCtrl *)(param_1 + 0x1a8),0,L"",0,-1,-1);
  iVar2 = 0;
  lVar3 = DAT_140406910 - DAT_140406908 >> 0x3f;
  if ((DAT_140406910 - DAT_140406908) / 0xb0 + lVar3 != lVar3) {
    lVar3 = 0;
    do {
      pwVar4 = (wchar_t *)(lVar3 + DAT_140406908);
      if (7 < *(ulonglong *)(lVar3 + 0x18 + DAT_140406908)) {
        pwVar4 = *(wchar_t **)pwVar4;
      }
      CListCtrl::InsertItem((CListCtrl *)(param_1 + 0x1a8),1,iVar2,pwVar4,0,0,0,0);
      if (*(char *)(lVar3 + 0x80 + DAT_140406908) != '\0') {
        CListCtrl::SetItemState((CListCtrl *)(param_1 + 0x1a8),iVar2,0x2000,0xf000);
      }
      iVar2 = iVar2 + 1;
      lVar3 = lVar3 + 0xb0;
    } while ((ulonglong)(longlong)iVar2 < (ulonglong)((DAT_140406910 - DAT_140406908) / 0xb0));
  }
  SendMessageW(*(HWND *)(param_1 + 0x1e8),0x101e,0,0xfffe);
  return 1;
}


=== FUN_14003f440 14003f440

void FUN_14003f440(longlong param_1)

{
  LRESULT LVar1;
  int iVar2;
  longlong lVar3;
  WPARAM wParam;
  
  iVar2 = 0;
  if ((DAT_140406910 - DAT_140406908) / 0xb0 != 0) {
    wParam = 0;
    lVar3 = 0;
    do {
      LVar1 = SendMessageW(*(HWND *)(param_1 + 0x1e8),0x102c,wParam,0xf000);
      iVar2 = iVar2 + 1;
      wParam = (WPARAM)iVar2;
      *(bool *)(lVar3 + 0x80 + DAT_140406908) = (int)LVar1 == 0x2000;
      lVar3 = lVar3 + 0xb0;
    } while (wParam < (ulonglong)((DAT_140406910 - DAT_140406908) / 0xb0));
  }
  FUN_1400ffd50(param_1);
  return;
}


=== FUN_1400e2b50 1400e2b50

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400e2b50(longlong param_1,uint param_2)

{
  longlong *plVar1;
  longlong lVar2;
  undefined1 auStack_48 [32];
  longlong *local_28;
  longlong *local_20;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_48;
  if ((((ulonglong)((DAT_140406910 - DAT_140406908) / 0xb0) < (ulonglong)param_2) &&
      (lVar2 = (ulonglong)(param_2 - 0x2008) * 0xb0 + DAT_140406908, *(char *)(lVar2 + 0x80) != '\0'
      )) && (*(longlong *)(lVar2 + 0xa8) != 0)) {
    local_20 = (longlong *)0x0;
    local_28 = (longlong *)FUN_1400f3188(0x28);
    if (local_28 == (longlong *)0x0) {
      plVar1 = (longlong *)0x0;
    }
    else {
      *local_28 = 0;
      local_28[1] = 0;
      local_28[2] = 0;
      local_28[3] = 0;
      local_28[4] = 0;
      *local_28 = (longlong)CMargretePluginContextImpl::vftable;
      local_28[1] = 0;
      local_28[2] = 0;
      local_28[3] = 0;
      *(undefined4 *)(local_28 + 4) = 0;
      plVar1 = local_28;
    }
    if (*(code **)*plVar1 == FUN_1400d4f10) {
      *(int *)(plVar1 + 4) = (int)plVar1[4] + 1;
    }
    else {
      (**(code **)*plVar1)(plVar1);
    }
    plVar1[1] = *(longlong *)(param_1 + 0xe8);
    plVar1[2] = param_1;
    local_20 = plVar1;
    (**(code **)(**(longlong **)(lVar2 + 0xa8) + 0x20))(*(longlong **)(lVar2 + 0xa8),plVar1);
    (**(code **)(*plVar1 + 8))(plVar1);
  }
  return 1;
}


=== FUN_1400e9700 1400e9700

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400e9700(undefined8 param_1,undefined8 param_2)

{
  longlong *plVar1;
  int iVar2;
  longlong lVar3;
  undefined8 uVar4;
  int iVar5;
  longlong lVar6;
  int iVar7;
  longlong lVar8;
  undefined1 auStack_388 [32];
  wchar_t *local_368;
  undefined4 local_360;
  undefined1 local_358 [304];
  longlong local_228 [64];
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_388;
  while ((lVar3 = FUN_140178b44(param_2,0), lVar3 == 0 || (*(int *)(lVar3 + 0x24) - 0x2008U < 0x28))
        ) {
    FUN_14017c410(param_2);
  }
  iVar7 = 0;
  lVar3 = DAT_140406910 - DAT_140406908 >> 0x3f;
  if ((DAT_140406910 - DAT_140406908) / 0xb0 + lVar3 != lVar3) {
    lVar6 = 0;
    lVar3 = DAT_140406908;
    lVar8 = DAT_140406910;
    iVar5 = 0x2008;
    do {
      if ((*(char *)(lVar6 + 0x80 + lVar3) != '\0') &&
         (plVar1 = *(longlong **)(lVar6 + 0xa8 + lVar3), plVar1 != (longlong *)0x0)) {
        iVar2 = (**(code **)(*plVar1 + 0x18))(plVar1,local_228,0xff);
        if (iVar2 == 0) {
          local_368 = (wchar_t *)(DAT_140406908 + 0x20 + lVar6);
          if (7 < *(ulonglong *)((longlong)local_368 + 0x18)) {
            local_368 = *(wchar_t **)local_368;
          }
          local_360 = 0;
          uVar4 = FUN_14018a108(local_358,iVar5,0,0xffffffff);
          FUN_14017969c(param_2,uVar4,iVar7);
        }
        else {
          local_360 = 0;
          local_368 = (wchar_t *)local_228;
          uVar4 = FUN_14018a108(local_358,iVar5,0,0xffffffff);
          FUN_14017969c(param_2,uVar4,iVar7);
        }
        FUN_14018a208(local_358);
        iVar7 = iVar7 + 1;
        lVar3 = DAT_140406908;
        lVar8 = DAT_140406910;
      }
      lVar6 = lVar6 + 0xb0;
      iVar2 = iVar5 + -0x2007;
      iVar5 = iVar5 + 1;
    } while ((ulonglong)(longlong)iVar2 < (ulonglong)((lVar8 - lVar3) / 0xb0));
    if (iVar7 != 0) {
      return;
    }
  }
  local_360 = 0;
  local_368 = L"(None)";
  uVar4 = FUN_14018a108(local_358,0x2008,0,0xffffffff);
  FUN_14017969c(param_2,uVar4,0);
  FUN_14018a208(local_358);
  return;
}


=== FUN_1400bf1c0 1400bf1c0

void FUN_1400bf1c0(longlong param_1)

{
  LPCWSTR lpFileName;
  LPCWSTR lpString;
  undefined8 local_50;
  undefined8 uStack_48;
  undefined8 local_40;
  undefined8 local_38;
  undefined1 local_30 [40];
  
  local_50 = 0;
  uStack_48 = 0;
  local_40 = 0;
  local_38 = 0;
  FUN_140003b50(&local_50,L"conf",4);
  lpFileName = (LPCWSTR)FUN_14000ce10(local_30,param_1 + 0x3a0,&local_50);
  if (7 < *(ulonglong *)(lpFileName + 0xc)) {
    lpFileName = *(LPCWSTR *)lpFileName;
  }
  lpString = (LPCWSTR)(param_1 + 0x3c0);
  if (7 < *(ulonglong *)(param_1 + 0x3d8)) {
    lpString = *(LPCWSTR *)lpString;
  }
  WritePrivateProfileStringW(L"app",L"lang",lpString,lpFileName);
  FUN_140002a40(local_30);
  FUN_140002a40(&local_50);
  return;
}


