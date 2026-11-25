=== FUN_14003d7f0 <- FUN_14003df50 14003df50

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_14003df50(longlong param_1)

{
  longlong *plVar1;
  char cVar2;
  HWND pHVar3;
  CWnd *pCVar4;
  longlong *plVar5;
  longlong lVar6;
  longlong *plVar7;
  int iVar8;
  undefined8 *puVar9;
  longlong lVar10;
  undefined4 uVar11;
  undefined1 auStack_78 [32];
  undefined4 local_58;
  undefined1 local_48 [16];
  longlong local_38;
  tagRECT local_30;
  ulonglong local_20;
  
  local_20 = DAT_1403f19c0 ^ (ulonglong)auStack_78;
  if (DAT_140406900 == 0) {
    FUN_140100198(L"No scripts loaded",0x10,0);
    PostMessageW(*(HWND *)(param_1 + 0x40),0x10,0,0);
    return 1;
  }
  FUN_1400ffcbc();
  if (*(char *)(param_1 + 400) != '\0') {
    FUN_14008f360(*(undefined8 *)(param_1 + 0x198));
  }
  FUN_14008e200(param_1);
  iVar8 = 0;
  plVar7 = (longlong *)*DAT_1404068f8;
  cVar2 = *(char *)((longlong)plVar7 + 0x19);
  do {
    if (cVar2 != '\0') {
      local_30.left = 0;
      local_30.top = 0;
      local_30.right = 0;
      local_30.bottom = 0;
      GetWindowRect(*(HWND *)(param_1 + 0x570),&local_30);
      pHVar3 = GetDesktopWindow();
      pCVar4 = CWnd::FromHandle(pHVar3);
      MapWindowPoints(*(HWND *)(pCVar4 + 0x40),*(HWND *)(param_1 + 0x40),(LPPOINT)&local_30,2);
      FUN_1400feec8(param_1 + 0x530,0);
      local_58 = 0;
      (**(code **)(*(longlong *)(param_1 + 0x428) + 0x2c8))
                (param_1 + 0x428,0x10000000,&local_30,param_1);
      uVar11 = FUN_140020570(&DAT_1404068f8,local_48,param_1 + 0x710);
      if ((*(char *)(local_38 + 0x19) != '\0') ||
         (cVar2 = FUN_140020710(uVar11,param_1 + 0x710,local_38 + 0x20), cVar2 != '\0')) {
                    /* WARNING: Subroutine does not return */
        FUN_1400f0d5c("invalid map<K, T> key");
      }
      FUN_1400948d0(param_1 + 0x428,local_38 + 0x40);
      GetWindowRect(*(HWND *)(param_1 + 0x380),&local_30);
      pHVar3 = GetDesktopWindow();
      pCVar4 = CWnd::FromHandle(pHVar3);
      MapWindowPoints(*(HWND *)(pCVar4 + 0x40),*(HWND *)(param_1 + 0x40),(LPPOINT)&local_30,2);
      local_58 = 0;
      (**(code **)(*(longlong *)(param_1 + 0x1a8) + 0x2c8))
                ((longlong *)(param_1 + 0x1a8),0x10000000,&local_30,param_1);
      FUN_14003d7f0(param_1);
      return 1;
    }
    plVar1 = plVar7 + 4;
    plVar5 = plVar7 + 8;
    if (7 < (ulonglong)plVar7[0xb]) {
      plVar5 = (longlong *)*plVar5;
    }
    SendMessageW(*(HWND *)(param_1 + 0x658),0x143,0,(LPARAM)plVar5);
    if (iVar8 == 0) {
LAB_14003e084:
      if ((longlong *)(param_1 + 0x710) != plVar1) {
        plVar5 = plVar1;
        if (7 < (ulonglong)plVar7[7]) {
          plVar5 = (longlong *)*plVar1;
        }
        FUN_14000cf80(param_1 + 0x710,plVar5,plVar7[6]);
      }
      SendMessageW(*(HWND *)(param_1 + 0x658),0x14e,(longlong)iVar8,0);
    }
    else {
      puVar9 = (undefined8 *)(param_1 + 0x730);
      plVar5 = plVar1;
      if (7 < (ulonglong)plVar7[7]) {
        plVar5 = (longlong *)*plVar1;
      }
      lVar6 = *(longlong *)(param_1 + 0x740);
      if (7 < *(ulonglong *)(param_1 + 0x748)) {
        puVar9 = (undefined8 *)*puVar9;
      }
      if (lVar6 == plVar7[6]) {
        if (lVar6 != 0) {
          lVar10 = (longlong)puVar9 - (longlong)plVar5;
          do {
            if (*(short *)((longlong)plVar5 + lVar10) != *(short *)plVar5) goto LAB_14003e0be;
            plVar5 = (longlong *)((longlong)plVar5 + 2);
            lVar6 = lVar6 + -1;
          } while (lVar6 != 0);
        }
        goto LAB_14003e084;
      }
    }
LAB_14003e0be:
    lVar6 = *(longlong *)(param_1 + 0x758);
    if (lVar6 == *(longlong *)(param_1 + 0x760)) {
      FUN_14003e8b0(param_1 + 0x750,lVar6);
    }
    else {
      FUN_1400034a0(lVar6,plVar1);
      *(longlong *)(param_1 + 0x758) = *(longlong *)(param_1 + 0x758) + 0x20;
    }
    plVar1 = (longlong *)plVar7[2];
    iVar8 = iVar8 + 1;
    if (*(char *)((longlong)plVar1 + 0x19) == '\0') {
      cVar2 = *(char *)(*plVar1 + 0x19);
      plVar7 = plVar1;
      plVar1 = (longlong *)*plVar1;
      while (cVar2 == '\0') {
        cVar2 = *(char *)(*plVar1 + 0x19);
        plVar7 = plVar1;
        plVar1 = (longlong *)*plVar1;
      }
    }
    else {
      cVar2 = *(char *)(plVar7[1] + 0x19);
      plVar5 = (longlong *)plVar7[1];
      plVar1 = plVar7;
      while ((plVar7 = plVar5, cVar2 == '\0' && (plVar1 == (longlong *)plVar7[2]))) {
        cVar2 = *(char *)(plVar7[1] + 0x19);
        plVar5 = (longlong *)plVar7[1];
        plVar1 = plVar7;
      }
    }
    cVar2 = *(char *)((longlong)plVar7 + 0x19);
  } while( true );
}


=== FUN_14003d7f0 <- FUN_14003e2e0 14003e2e0

void FUN_14003e2e0(longlong param_1,undefined8 param_2,longlong param_3)

{
  if (param_3 == *(longlong *)(param_1 + 0x468)) {
    FUN_14003d7f0();
  }
  OnCommand(param_1,param_2,param_3);
  return;
}


=== FUN_14003d7f0 <- FUN_14003e330 14003e330

void FUN_14003e330(longlong param_1)

{
  undefined8 *puVar1;
  undefined8 *puVar2;
  char cVar3;
  int extraout_EAX;
  LRESULT LVar4;
  undefined8 *puVar5;
  undefined1 local_28 [16];
  longlong local_18;
  
  LVar4 = SendMessageW(*(HWND *)(param_1 + 0x658),0x147,0,0);
  extraout_EAX = (int)LVar4;
  if (-1 < extraout_EAX) {
    if ((ulonglong)(longlong)extraout_EAX <
        (ulonglong)(*(longlong *)(param_1 + 0x758) - *(longlong *)(param_1 + 0x750) >> 5)) {
      puVar5 = (undefined8 *)((longlong)extraout_EAX * 0x20 + *(longlong *)(param_1 + 0x750));
      puVar2 = (undefined8 *)(param_1 + 0x710);
      if (puVar2 != puVar5) {
        puVar1 = puVar5 + 2;
        if (7 < (ulonglong)puVar5[3]) {
          puVar5 = (undefined8 *)*puVar5;
        }
        FUN_14000cf80(puVar2,puVar5,*puVar1);
      }
      FUN_140020570(&DAT_1404068f8,local_28,puVar2);
      if ((*(char *)(local_18 + 0x19) != '\0') || (cVar3 = FUN_140020710(), cVar3 != '\0')) {
                    /* WARNING: Subroutine does not return */
        FUN_1400f0d5c("invalid map<K, T> key");
      }
      FUN_1400948d0(param_1 + 0x428,local_18 + 0x40);
      if (*(longlong *)(param_1 + 0x708) != 0) {
        lua_close();
        *(undefined8 *)(param_1 + 0x708) = 0;
      }
      FUN_14003d7f0(param_1);
      return;
    }
  }
  return;
}


