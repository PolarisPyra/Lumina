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


=== FUN_140095ed0 <- FUN_140095950 140095950

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Type propagation algorithm not settling */

void FUN_140095950(longlong *param_1,undefined8 *param_2)

{
  int *piVar1;
  ushort uVar2;
  ulonglong uVar3;
  int iVar4;
  int iVar5;
  undefined8 uVar6;
  longlong *plVar7;
  ushort *puVar8;
  ulonglong uVar9;
  undefined8 *puVar10;
  undefined8 *******pppppppuVar11;
  longlong lVar12;
  longlong lVar13;
  undefined4 uVar14;
  undefined1 auStack_1f8 [32];
  longlong local_1d8;
  longlong local_1d0;
  undefined8 uStack_1c8;
  undefined8 local_1c0;
  undefined8 local_1b8;
  longlong local_1b0;
  undefined8 local_1a8;
  undefined8 uStack_1a0;
  longlong local_198;
  undefined8 local_190;
  longlong *local_188;
  longlong *plStack_180;
  undefined8 local_178;
  undefined8 local_170;
  undefined1 local_168 [32];
  undefined1 local_148 [32];
  undefined8 *local_128;
  undefined8 *******local_120;
  undefined8 uStack_118;
  ulonglong local_110;
  ulonglong local_108;
  undefined8 *******local_f8;
  undefined8 uStack_f0;
  undefined8 local_e8;
  ulonglong uStack_e0;
  undefined8 *******local_d8;
  undefined8 uStack_d0;
  undefined8 local_c8;
  ulonglong uStack_c0;
  longlong local_b8;
  longlong lStack_b0;
  undefined8 local_a8;
  longlong local_98;
  undefined8 uStack_90;
  undefined8 local_88;
  undefined8 uStack_80;
  undefined8 local_78;
  undefined8 uStack_70;
  undefined8 local_68;
  undefined8 *******local_60 [3];
  ulonglong local_48;
  ulonglong local_40;
  
  local_40 = DAT_1403f19c0 ^ (ulonglong)auStack_1f8;
  local_1d0 = 0;
  uStack_1c8 = 0;
  local_1c0 = 0;
  local_1b8 = 0;
  local_128 = param_2;
  FUN_140003b50(&local_1d0,L"*.lua",5);
  puVar10 = param_2;
  if (7 < (ulonglong)param_2[3]) {
    puVar10 = (undefined8 *)*param_2;
  }
  local_188 = (longlong *)0x0;
  plStack_180 = (longlong *)0x0;
  local_178 = 0;
  local_170 = 0;
  FUN_140003b50(&local_188,puVar10,param_2[2]);
  local_1a8 = 0;
  uStack_1a0 = 0;
  local_198 = 0;
  local_190 = 0;
  FUN_140003b50(&local_1a8,L"scripts",7);
  uVar6 = FUN_14000ce10(local_148,&DAT_140406880,&local_1a8);
  uVar6 = FUN_14000ce10(local_168,uVar6,&local_188);
  FUN_14000ce10(local_60,uVar6,&local_1d0);
  FUN_140002a40(local_168);
  FUN_140002a40(local_148);
  FUN_140002a40(&local_1a8);
  FUN_140002a40(&local_188);
  FUN_140002a40(&local_1d0);
  lVar12 = *param_1;
  FUN_1400980b0(param_1,param_1,*(undefined8 *)(lVar12 + 8));
  *(longlong *)(lVar12 + 8) = lVar12;
  *(longlong *)lVar12 = lVar12;
  *(longlong *)(lVar12 + 0x10) = lVar12;
  param_1[1] = 0;
  local_98 = 0;
  uStack_90 = 0;
  local_88 = 0;
  uStack_80 = 0;
  local_78 = 0;
  uStack_70 = 0;
  local_68 = 0;
  FUN_140125ab4(&local_98);
  pppppppuVar11 = local_60;
  if (7 < local_48) {
    pppppppuVar11 = local_60[0];
  }
  iVar4 = FUN_140125dac(&local_98,pppppppuVar11,0);
  do {
    do {
      if (iVar4 == 0) {
        FUN_140125cb8(&local_98);
        FUN_140002a40(local_60);
        FUN_140002a40(param_2);
        return;
      }
      iVar4 = FUN_14012609c(&local_98);
      iVar5 = FUN_140126658(&local_98);
    } while ((iVar5 != 0) || (iVar5 = (**(code **)(local_98 + 0x70))(&local_98,0x10), iVar5 != 0));
    uStack_f0 = 0;
    local_e8 = 0;
    uStack_e0 = 7;
    local_f8 = (undefined8 *******)0x0;
    uStack_d0 = 0;
    local_c8 = 0;
    uStack_c0 = 7;
    local_d8 = (undefined8 *******)0x0;
    local_b8 = 0;
    lStack_b0 = 0;
    local_a8 = 0;
    plVar7 = (longlong *)FUN_1401262f4(&local_98,&local_1b0);
    local_120 = (undefined8 *******)0x0;
    uStack_118 = 0;
    local_110 = 0;
    local_108 = 0;
    lVar12 = -1;
    do {
      lVar12 = lVar12 + 1;
    } while (*(short *)(*plVar7 + lVar12 * 2) != 0);
    FUN_140003b50(&local_120);
    LOCK();
    piVar1 = (int *)(local_1b0 + -8);
    iVar5 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar5 < 2) {
      (**(code **)(**(longlong **)(local_1b0 + -0x18) + 8))();
    }
    plVar7 = (longlong *)FUN_14012622c(&local_98,&local_1d8);
    lVar12 = -1;
    do {
      lVar12 = lVar12 + 1;
    } while (*(short *)(*plVar7 + lVar12 * 2) != 0);
    local_1d0 = 0;
    uStack_1c8 = 0;
    local_1c0 = 0;
    local_1b8 = 0;
    FUN_140003b50(&local_1d0);
    FUN_140003010(&local_d8,&local_1d0);
    FUN_140002a40(&local_1d0);
    LOCK();
    piVar1 = (int *)(local_1d8 + -8);
    iVar5 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar5 < 2) {
      (**(code **)(**(longlong **)(local_1d8 + -0x18) + 8))();
    }
    pppppppuVar11 = &local_120;
    if (7 < local_108) {
      pppppppuVar11 = local_120;
    }
    uVar14 = FUN_14000cf80(&local_f8,pppppppuVar11,local_110);
    FUN_140095ed0(uVar14,&local_f8);
    FUN_140020570(param_1,&local_1a8,&local_120);
    if (*(char *)(local_198 + 0x19) == '\0') {
      puVar8 = (ushort *)(local_198 + 0x20);
      uVar3 = *(ulonglong *)(local_198 + 0x30);
      if (7 < *(ulonglong *)(local_198 + 0x38)) {
        puVar8 = *(ushort **)puVar8;
      }
      pppppppuVar11 = &local_120;
      if (7 < local_108) {
        pppppppuVar11 = local_120;
      }
      uVar9 = local_110;
      if (uVar3 < local_110) {
        uVar9 = uVar3;
      }
      lVar12 = local_198;
      if (uVar9 != 0) {
        lVar13 = (longlong)pppppppuVar11 - (longlong)puVar8;
        do {
          uVar2 = *(ushort *)(lVar13 + (longlong)puVar8);
          if (uVar2 != *puVar8) {
            if (*puVar8 <= uVar2) goto LAB_140095dbf;
            goto LAB_140095cf1;
          }
          puVar8 = puVar8 + 1;
          uVar9 = uVar9 - 1;
        } while (uVar9 != 0);
      }
      if (local_110 < uVar3) goto LAB_140095cf1;
    }
    else {
LAB_140095cf1:
      if (param_1[1] == 0x1af286bca1af286) {
                    /* WARNING: Subroutine does not return */
        FUN_140008790();
      }
      lVar12 = *param_1;
      plStack_180 = (longlong *)0x0;
      local_188 = param_1;
      plVar7 = (longlong *)FUN_1400f3188(0x98);
      plStack_180 = plVar7;
      FUN_1400034a0(plVar7 + 4,&local_120);
      plVar7[10] = 0;
      plVar7[0xb] = 0;
      plVar7[0xe] = 0;
      plVar7[0xf] = 0;
      plVar7[0x10] = 0;
      plVar7[0x11] = 0;
      plVar7[8] = 0;
      plVar7[9] = 0;
      plVar7[10] = 0;
      plVar7[0xb] = 7;
      *(undefined2 *)(plVar7 + 8) = 0;
      plVar7[0xc] = 0;
      plVar7[0xd] = 0;
      plVar7[0xe] = 0;
      plVar7[0xf] = 7;
      *(undefined2 *)(plVar7 + 0xc) = 0;
      plVar7[0x10] = 0;
      plVar7[0x11] = 0;
      plVar7[0x12] = 0;
      *plVar7 = lVar12;
      plVar7[1] = lVar12;
      plVar7[2] = lVar12;
      *(undefined2 *)(plVar7 + 3) = 0;
      plStack_180 = (longlong *)0x0;
      lVar12 = FUN_140007ce0(param_1,&local_1a8,plVar7);
    }
LAB_140095dbf:
    if ((undefined8 ********)(lVar12 + 0x40) != &local_f8) {
      pppppppuVar11 = &local_f8;
      if (7 < uStack_e0) {
        pppppppuVar11 = local_f8;
      }
      FUN_14000cf80((undefined8 *******)(lVar12 + 0x40),pppppppuVar11,local_e8);
    }
    if ((undefined8 ********)(lVar12 + 0x60) != &local_d8) {
      pppppppuVar11 = &local_d8;
      if (7 < uStack_c0) {
        pppppppuVar11 = local_d8;
      }
      FUN_14000cf80((undefined8 *******)(lVar12 + 0x60),pppppppuVar11,local_c8);
    }
    if ((longlong *)(lVar12 + 0x80) != &local_b8) {
      FUN_140098150((longlong *)(lVar12 + 0x80),local_b8,(lStack_b0 - local_b8) / 0x50);
    }
    FUN_140002a40(&local_120);
    FUN_14003e4c0(&local_b8);
    FUN_140002a40(&local_d8);
    FUN_140002a40(&local_f8);
  } while( true );
}


=== FUN_14003d230 <- FUN_14003d7f0 14003d7f0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14003d7f0(longlong param_1)

{
  int *piVar1;
  double dVar2;
  char cVar3;
  int iVar4;
  uint uVar5;
  undefined8 uVar6;
  undefined8 *puVar7;
  ulonglong uVar8;
  longlong *plVar9;
  longlong lVar10;
  undefined8 *puVar11;
  undefined8 ****ppppuVar12;
  int iVar13;
  wchar_t *pwVar14;
  longlong lVar15;
  int iVar16;
  int iVar17;
  undefined8 *puVar18;
  longlong lVar19;
  undefined4 uVar20;
  undefined1 auStack_178 [32];
  undefined8 local_158;
  undefined8 local_150;
  int local_148;
  ulonglong local_140;
  undefined8 local_138;
  undefined8 uStack_130;
  undefined8 local_128;
  undefined8 local_120;
  undefined8 local_118;
  undefined8 uStack_110;
  undefined8 local_108;
  undefined8 uStack_100;
  undefined8 local_f8;
  longlong lStack_f0;
  longlong local_e8;
  ulonglong uStack_e0;
  undefined8 ****local_d8 [2];
  undefined8 local_c8;
  ulonglong local_c0;
  undefined8 local_b8;
  undefined8 uStack_b0;
  undefined8 local_a8;
  undefined8 local_a0;
  undefined8 local_98;
  undefined8 uStack_90;
  undefined8 local_88;
  undefined8 uStack_80;
  undefined8 local_78;
  undefined8 uStack_70;
  undefined8 local_68;
  undefined8 uStack_60;
  undefined8 *local_58;
  undefined8 *puStack_50;
  undefined8 local_48;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_178;
  iVar16 = 0;
  if (*(longlong *)(param_1 + 0x1e8) != 0) {
    if (*(longlong *)(param_1 + 0x768) != *(longlong *)(param_1 + 0x770)) {
      *(longlong *)(param_1 + 0x770) = *(longlong *)(param_1 + 0x768);
    }
    lVar19 = -1;
    if (*(longlong *)(param_1 + 0x708) == 0) {
      uVar6 = luaL_newstate();
      *(undefined8 *)(param_1 + 0x708) = uVar6;
      luaL_openlibs(uVar6);
      uVar20 = FUN_140020570(&DAT_1404068f8,&local_f8,param_1 + 0x710);
      if (*(char *)(local_e8 + 0x19) != '\0') goto LAB_14003def1;
      lVar10 = local_e8;
      cVar3 = FUN_140020710(uVar20,param_1 + 0x710,local_e8 + 0x20);
      if (cVar3 != '\0') goto LAB_14003def1;
      FUN_1400034a0(&local_b8,lVar10 + 0x60);
      FUN_1400034a0(local_d8,&local_b8);
      puVar7 = (undefined8 *)FUN_140003a10(&local_138,local_d8);
      if (0xf < (ulonglong)puVar7[3]) {
        puVar7 = (undefined8 *)*puVar7;
      }
      iVar4 = luaL_loadfilex(*(undefined8 *)(param_1 + 0x708),puVar7,0);
      if (iVar4 == 0) {
        local_150 = 0;
        local_158 = 0;
        lua_pcallk(*(undefined8 *)(param_1 + 0x708),0,0xffffffff,0);
      }
      FUN_140003430(&local_138);
      FUN_140002a40(&local_b8);
    }
    lua_createtable(*(undefined8 *)(param_1 + 0x708),0,0);
    lua_setglobal(*(undefined8 *)(param_1 + 0x708),"g_Elements");
    local_98 = 0;
    uStack_90 = 0;
    local_88 = 0;
    uStack_80 = 0;
    local_78 = 0;
    uStack_70 = 0;
    local_68 = 0;
    uStack_60 = 0;
    local_58 = (undefined8 *)0x0;
    puStack_50 = (undefined8 *)0x0;
    local_48 = 0;
    uVar20 = FUN_140020570(&DAT_1404068f8,&local_f8,param_1 + 0x710);
    lVar10 = local_e8;
    if ((*(char *)(local_e8 + 0x19) != '\0') ||
       (cVar3 = FUN_140020710(uVar20,param_1 + 0x710,local_e8 + 0x20), cVar3 != '\0')) {
LAB_14003def1:
                    /* WARNING: Subroutine does not return */
      FUN_1400f0d5c("invalid map<K, T> key");
    }
    FUN_1400034a0(&local_98,lVar10 + 0x40);
    FUN_1400034a0(&local_78,lVar10 + 0x60);
    local_58 = (undefined8 *)0x0;
    puStack_50 = (undefined8 *)0x0;
    local_48 = 0;
    FUN_14003e580(&local_58,(*(longlong *)(lVar10 + 0x88) - *(longlong *)(lVar10 + 0x80)) / 0x50);
    puVar7 = puStack_50;
    if (local_58 != puStack_50) {
      puVar18 = local_58 + 1;
      do {
        iVar4 = *(int *)(puVar18 + -1);
        if (((iVar4 == 0) || (iVar4 == 2)) || (iVar4 == 3)) {
          uVar8 = FUN_140002ef0(local_d8,puVar18);
          local_140 = uVar8;
          plVar9 = (longlong *)FUN_140095390(param_1 + 0x518,&local_f8,uVar8);
          iVar4 = (**(code **)(**(longlong **)(*plVar9 + 0x40) + 0x10))();
          FUN_140003430(uVar8);
          lua_pushinteger(*(undefined8 *)(param_1 + 0x708),(longlong)iVar4);
          puVar11 = puVar18;
          if (0xf < (ulonglong)puVar18[3]) {
            puVar11 = (undefined8 *)*puVar18;
          }
          lua_setglobal(*(undefined8 *)(param_1 + 0x708),puVar11);
        }
        puVar11 = puVar18 + 9;
        puVar18 = puVar18 + 10;
      } while (puVar11 != puVar7);
    }
    lua_getglobal(*(undefined8 *)(param_1 + 0x708),&DAT_14034d8dc);
    local_150 = 0;
    local_158 = 0;
    iVar4 = lua_pcallk(*(undefined8 *)(param_1 + 0x708),0,0,0);
    if (iVar4 == 0) {
      uVar5 = lua_gettop(*(undefined8 *)(param_1 + 0x708));
      lua_settop(*(undefined8 *)(param_1 + 0x708),~uVar5);
      lua_getglobal(*(undefined8 *)(param_1 + 0x708),"g_Elements");
      local_140 = lua_rawlen(*(undefined8 *)(param_1 + 0x708),0xffffffff);
      local_148 = -1;
      if (local_140 != 0) {
        do {
          lua_rawgeti(*(undefined8 *)(param_1 + 0x708),0xffffffff,(longlong)(iVar16 + 1));
          lua_getfield(*(undefined8 *)(param_1 + 0x708),0xffffffff,"width");
          dVar2 = (double)lua_tonumberx(*(undefined8 *)(param_1 + 0x708),0xffffffff,0);
          iVar4 = (int)dVar2;
          lua_settop(*(undefined8 *)(param_1 + 0x708),0xfffffffe);
          lua_getfield(*(undefined8 *)(param_1 + 0x708),0xffffffff,&DAT_14034d9e0);
          dVar2 = (double)lua_tonumberx(*(undefined8 *)(param_1 + 0x708),0xffffffff,0);
          iVar13 = (int)dVar2;
          lua_settop(*(undefined8 *)(param_1 + 0x708),0xfffffffe);
          lua_getfield(*(undefined8 *)(param_1 + 0x708),0xffffffff,&DAT_14034d9e4);
          dVar2 = (double)lua_tonumberx(*(undefined8 *)(param_1 + 0x708),0xffffffff,0);
          iVar17 = (int)dVar2;
          lStack_f0 = CONCAT44(lStack_f0._4_4_,iVar17);
          lua_settop(*(undefined8 *)(param_1 + 0x708),0xfffffffe);
          if (iVar13 < 0) {
            iVar13 = 0;
          }
          else if (0xf < iVar13) {
            iVar13 = 0xf;
          }
          if (iVar4 < 1) {
            iVar4 = 1;
          }
          else if (0x10 - iVar13 < iVar4) {
            iVar4 = 0x10 - iVar13;
          }
          local_f8 = (undefined8 *)CONCAT44(iVar4,iVar13);
          if (local_148 < iVar17) {
            piVar1 = *(int **)(param_1 + 0x770);
            if (piVar1 == *(int **)(param_1 + 0x778)) {
              FUN_14003ec40(param_1 + 0x768,piVar1,&local_f8);
              local_148 = (int)lStack_f0;
            }
            else {
              *piVar1 = iVar13;
              piVar1[1] = iVar4;
              piVar1[2] = iVar17;
              *(longlong *)(param_1 + 0x770) = *(longlong *)(param_1 + 0x770) + 0xc;
              local_148 = iVar17;
            }
          }
          lua_settop(*(undefined8 *)(param_1 + 0x708),0xfffffffe);
          iVar16 = iVar16 + 1;
        } while ((ulonglong)(longlong)iVar16 < local_140);
      }
      FUN_14003d230(param_1 + 0x1a8,param_1 + 0x768);
      InvalidateRect(*(HWND *)(param_1 + 0x1e8),(RECT *)0x0,0);
    }
    else {
      pwVar14 = L"";
      switch(iVar4) {
      case 1:
        pwVar14 = L"Can not use yield.";
        break;
      case 2:
        pwVar14 = L"Runtime error.";
        break;
      case 3:
        pwVar14 = L"Syntax error.";
        break;
      case 4:
        pwVar14 = L"Memory allocation error.";
        break;
      case 5:
        pwVar14 = L"Message handler error.";
        break;
      case 6:
        pwVar14 = L"File io error.";
      }
      lVar10 = lua_tolstring(*(undefined8 *)(param_1 + 0x708),0xffffffff,0);
      local_138 = 0;
      uStack_130 = 0;
      local_128 = 0;
      local_120 = 0;
      lVar15 = -1;
      do {
        lVar15 = lVar15 + 1;
      } while (*(char *)(lVar10 + lVar15) != '\0');
      FUN_140003d30(&local_138,lVar10);
      FUN_1400037b0(local_d8,&local_138);
      local_b8 = 0;
      uStack_b0 = 0;
      local_a8 = 0;
      local_a0 = 0;
      do {
        lVar19 = lVar19 + 1;
      } while (pwVar14[lVar19] != L'\0');
      FUN_140003b50(&local_b8,pwVar14,lVar19);
      puVar7 = (undefined8 *)FUN_140008910(&local_b8,&DAT_1403484c8,2);
      local_118 = *puVar7;
      uStack_110 = puVar7[1];
      local_108 = puVar7[2];
      uStack_100 = puVar7[3];
      puVar7[2] = 0;
      puVar7[3] = 7;
      *(undefined2 *)puVar7 = 0;
      ppppuVar12 = local_d8;
      if (7 < local_c0) {
        ppppuVar12 = local_d8[0];
      }
      plVar9 = (longlong *)FUN_140008910(&local_118,ppppuVar12,local_c8);
      local_f8 = (undefined8 *)*plVar9;
      lStack_f0 = plVar9[1];
      local_e8 = plVar9[2];
      uStack_e0 = plVar9[3];
      plVar9[2] = 0;
      plVar9[3] = 7;
      *(undefined2 *)plVar9 = 0;
      puVar7 = &local_f8;
      if (7 < uStack_e0) {
        puVar7 = local_f8;
      }
      FUN_140100198(puVar7,0x10,0);
      FUN_140002a40(&local_f8);
      FUN_140002a40(&local_118);
      FUN_140002a40(&local_b8);
      uVar5 = lua_gettop(*(undefined8 *)(param_1 + 0x708));
      lua_settop(*(undefined8 *)(param_1 + 0x708),~uVar5);
      FUN_140002a40(local_d8);
    }
    FUN_14003e4c0(&local_58);
    FUN_140002a40(&local_78);
    FUN_140002a40(&local_98);
  }
  return;
}


