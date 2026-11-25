=== FUN_1400948d0 1400948d0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1400948d0(longlong param_1,longlong param_2)

{
  int *piVar1;
  longlong *plVar2;
  longlong lVar3;
  longlong lVar4;
  undefined8 *puVar5;
  uint uVar6;
  int iVar7;
  HWND pHVar8;
  CWnd *pCVar9;
  void *pvVar10;
  CGdiObject *pCVar11;
  int iVar12;
  longlong *plVar13;
  longlong lVar14;
  float fVar15;
  undefined1 auStack_128 [32];
  float local_108;
  longlong local_100;
  CGdiObject *local_f8;
  int local_e8;
  undefined1 local_e0 [32];
  undefined8 *local_c0;
  longlong *local_b8;
  undefined1 local_b0 [16];
  tagRECT local_a0;
  undefined8 *local_90;
  longlong *plStack_88;
  undefined4 local_80;
  undefined4 local_7c;
  undefined4 local_78;
  int local_74;
  int local_70;
  undefined8 local_6c;
  ulonglong local_60;
  
  local_60 = DAT_1403f19c0 ^ (ulonglong)auStack_128;
  uVar6 = GetDpiForWindow(*(undefined8 *)(param_1 + 0x40));
  fVar15 = (float)((double)uVar6 / _DAT_140398700);
  pHVar8 = GetParent(*(HWND *)(param_1 + 0x40));
  pCVar9 = CWnd::FromHandle(pHVar8);
  pvVar10 = (void *)SendMessageW(*(HWND *)(pCVar9 + 0x40),0x31,0,0);
  pCVar11 = CGdiObject::FromHandle(pvVar10);
  local_a0.left = 0;
  local_a0.top = 0;
  local_a0.right = 0;
  local_a0.bottom = 0;
  GetWindowRect(*(HWND *)(param_1 + 0x40),&local_a0);
  iVar12 = local_a0.right - local_a0.left;
  iVar7 = GetSystemMetrics(2);
  local_e8 = (int)((float)iVar12 / fVar15 - (float)iVar7);
  lVar14 = *(longlong *)(param_1 + 0xf0);
  plVar13 = *(longlong **)(lVar14 + 8);
  if (*(char *)((longlong)*(longlong **)(lVar14 + 8) + 0x19) == '\0') {
    do {
      FUN_140095500(param_1 + 0xf0,param_1 + 0xf0,plVar13[2]);
      plVar2 = (longlong *)*plVar13;
      FUN_140094be0(plVar13 + 4);
      FUN_140004c40(plVar13,0x50);
      plVar13 = plVar2;
    } while (*(char *)((longlong)plVar2 + 0x19) == '\0');
  }
  *(longlong *)(lVar14 + 8) = lVar14;
  *(longlong *)lVar14 = lVar14;
  *(longlong *)(lVar14 + 0x10) = lVar14;
  *(undefined8 *)(param_1 + 0xf8) = 0;
  iVar7 = 0;
  lVar3 = *(longlong *)(param_2 + 0x48);
  for (lVar14 = *(longlong *)(param_2 + 0x40); lVar14 != lVar3; lVar14 = lVar14 + 0x50) {
    local_90 = (undefined8 *)0x0;
    plStack_88 = (longlong *)0x0;
    FUN_140094560(&local_90,lVar14);
    plVar13 = plStack_88;
    puVar5 = local_90;
    if (local_90 == (undefined8 *)0x0) {
      if (plStack_88 != (longlong *)0x0) {
        LOCK();
        plVar2 = plStack_88 + 1;
        lVar4 = *plVar2;
        *(int *)plVar2 = (int)*plVar2 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*plStack_88)(plStack_88);
          LOCK();
          piVar1 = (int *)((longlong)plVar13 + 0xc);
          iVar12 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar12 == 1) {
            (**(code **)(*plVar13 + 8))(plVar13);
          }
        }
      }
    }
    else {
      local_108 = fVar15;
      local_100 = param_1;
      local_f8 = pCVar11;
      iVar12 = (**(code **)*local_90)(local_90,0,iVar7,local_e8);
      iVar7 = iVar7 + iVar12;
      FUN_140002ef0(local_e0,lVar14 + 8);
      local_c0 = puVar5;
      local_b8 = plStack_88;
      local_90 = (undefined8 *)0x0;
      plStack_88 = (longlong *)0x0;
      FUN_140095670(param_1 + 0xf0,local_b0,local_e0);
      plVar13 = local_b8;
      if (local_b8 != (longlong *)0x0) {
        LOCK();
        plVar2 = local_b8 + 1;
        lVar4 = *plVar2;
        *(int *)plVar2 = (int)*plVar2 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*local_b8)(local_b8);
          LOCK();
          piVar1 = (int *)((longlong)plVar13 + 0xc);
          iVar12 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar12 == 1) {
            (**(code **)(*plVar13 + 8))(plVar13);
          }
        }
      }
      FUN_140003430(local_e0);
    }
  }
  *(undefined4 *)(param_1 + 0x100) = 0;
  local_6c = 0;
  local_80 = 0x1c;
  local_7c = 7;
  local_70 = local_a0.bottom - local_a0.top;
  local_78 = 0;
  local_74 = (int)((float)iVar7 * fVar15);
  FUN_1400f9794(param_1,1,&local_80);
  *(bool *)(param_1 + 0x104) = (float)(local_a0.bottom - local_a0.top) < (float)iVar7 * fVar15;
  return;
}


=== FUN_14003d230 14003d230

void FUN_14003d230(longlong param_1,longlong *param_2)

{
  longlong *plVar1;
  longlong lVar2;
  longlong lVar3;
  ulonglong uVar4;
  longlong lVar5;
  ulonglong uVar6;
  
  plVar1 = (longlong *)(param_1 + 0xf0);
  if (plVar1 != param_2) {
    lVar3 = *param_2;
    lVar2 = (param_2[1] - lVar3) / 6 + (param_2[1] - lVar3 >> 0x3f);
    lVar5 = *plVar1;
    uVar4 = (lVar2 >> 1) - (lVar2 >> 0x3f);
    if ((ulonglong)((*(longlong *)(param_1 + 0x100) - lVar5) / 0xc) < uVar4) {
      FUN_14003e6e0(plVar1,uVar4);
      lVar5 = *plVar1;
      lVar2 = uVar4 * 0xc;
      FUN_1402d2760(lVar5,lVar3,lVar2);
    }
    else {
      lVar2 = *(longlong *)(param_1 + 0xf8) - lVar5;
      lVar2 = lVar2 / 6 + (lVar2 >> 0x3f);
      uVar6 = (lVar2 >> 1) - (lVar2 >> 0x3f);
      if (uVar6 < uVar4) {
        FUN_1402d2760(lVar5,lVar3,uVar6 * 0xc);
        lVar5 = *(longlong *)(param_1 + 0xf8);
        lVar3 = uVar6 * 0xc + lVar3;
        uVar4 = uVar4 - uVar6;
      }
      lVar2 = uVar4 * 0xc;
      FUN_1402d2760(lVar5,lVar3,lVar2);
    }
    *(longlong *)(param_1 + 0xf8) = lVar2 + lVar5;
  }
  return;
}


=== FUN_14003e2e0 14003e2e0

void FUN_14003e2e0(longlong param_1,undefined8 param_2,longlong param_3)

{
  if (param_3 == *(longlong *)(param_1 + 0x468)) {
    FUN_14003d7f0();
  }
  OnCommand(param_1,param_2,param_3);
  return;
}


=== FUN_14003e330 14003e330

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


=== FUN_14003df50 14003df50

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


