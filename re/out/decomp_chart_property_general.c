=== FUN_140023db0 140023db0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140023db0(longlong param_1)

{
  longlong lVar1;
  HGDIOBJ ho;
  HFONT pHVar2;
  WPARAM wParam;
  undefined1 auStack_298 [32];
  LOGFONTW local_278;
  undefined4 local_218 [56];
  LONG local_138;
  LONG local_128;
  BYTE local_124;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_298;
  lVar1 = param_1 + 0x1a0;
  ho = (HGDIOBJ)FUN_1400fd068(lVar1);
  DeleteObject(ho);
  GetObjectW(DAT_140403510,0x5c,&local_278);
  local_218[0] = 0x1f8;
  FUN_140123b18(&DAT_140403360,local_218);
  local_278.lfHeight = local_138;
  local_278.lfWeight = local_128;
  local_278.lfItalic = local_124;
  pHVar2 = CreateFontIndirectW(&local_278);
  Attach(lVar1,pHVar2);
  if (lVar1 == 0) {
    wParam = 0;
  }
  else {
    wParam = *(WPARAM *)(param_1 + 0x1a8);
  }
  SendMessageW(*(HWND *)(param_1 + 0x1f0),0x30,wParam,1);
  return;
}


=== FUN_140023ea0 140023ea0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140023ea0(longlong param_1,char param_2)

{
  longlong *plVar1;
  code *pcVar2;
  bool bVar3;
  bool bVar4;
  HWND pHVar5;
  CWnd *pCVar6;
  longlong lVar7;
  undefined8 *puVar8;
  undefined8 *puVar9;
  wchar_t *pwVar10;
  undefined8 *puVar11;
  undefined4 uVar12;
  longlong lVar13;
  undefined8 ***pppuVar14;
  wchar_t *pwVar15;
  ushort uVar16;
  undefined1 auStack_e8 [32];
  undefined4 local_c8;
  ulonglong local_c0;
  ulonglong uStack_b8;
  undefined8 local_a8;
  undefined8 uStack_a0;
  undefined8 local_98;
  undefined8 local_90;
  undefined8 local_88;
  undefined8 uStack_80;
  undefined8 local_78;
  undefined8 uStack_70;
  undefined8 ***local_68;
  undefined8 uStack_60;
  undefined8 ***local_58;
  undefined8 uStack_50;
  ulonglong local_48;
  ulonglong uStack_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_e8;
  local_c8 = 0;
  pHVar5 = GetParent(*(HWND *)(param_1 + 0x40));
  pCVar6 = CWnd::FromHandle(pHVar5);
  if (param_2 == '\0') {
    lVar7 = (**(code **)(**(longlong **)(param_1 + 0x8e8) + 0x160))();
    uVar16 = *(ushort *)(lVar7 + 8);
  }
  else {
    uVar16 = (ushort)*(byte *)(*(longlong *)(pCVar6 + 0x7e60) + 0xc);
  }
  pwVar15 = (wchar_t *)0x0;
  uVar12 = *(undefined4 *)(*(longlong *)(pCVar6 + 0x7e60) + 0xb0);
  if (param_2 == '\0') {
    lVar7 = (**(code **)(**(longlong **)(param_1 + 0x898) + 0x160))();
    uVar12 = 2;
    if (*(longlong *)(lVar7 + 8) == 0) {
      local_88 = 0;
      uStack_80 = 0;
      local_78 = 0;
      uStack_70 = 0;
      FUN_140003b50(&local_88,&DAT_14034796c,0);
      puVar8 = &local_88;
      bVar4 = true;
      bVar3 = false;
      puVar9 = &local_78;
      puVar11 = &uStack_70;
    }
    else {
      local_a8 = 0;
      uStack_a0 = 0;
      local_98 = 0;
      local_90 = 0;
      lVar13 = -1;
      do {
        lVar13 = lVar13 + 1;
      } while (*(short *)(*(longlong *)(lVar7 + 8) + lVar13 * 2) != 0);
      FUN_140003b50(&local_a8);
      puVar8 = &local_a8;
      bVar4 = false;
      bVar3 = true;
      puVar9 = &local_98;
      puVar11 = &local_90;
    }
    uStack_50 = puVar8[1];
    local_68 = (undefined8 ***)*puVar8;
    uStack_60 = uStack_50;
    local_58 = (undefined8 ***)*puVar8;
    local_c0 = puVar8[2];
    uStack_b8 = puVar8[3];
    *puVar9 = 0;
    *puVar11 = 7;
    *(undefined2 *)puVar8 = 0;
    local_48 = local_c0;
    uStack_40 = uStack_b8;
    if (bVar3) {
      FUN_140002a40(&local_a8);
    }
    if (bVar4) {
      FUN_140002a40(&local_88);
    }
    pppuVar14 = &local_58;
    if (7 < uStack_b8) {
      pppuVar14 = local_68;
    }
    if (local_c0 == 5) {
      pwVar10 = L"BASIC";
      lVar7 = 5;
      do {
        if (*(wchar_t *)((longlong)(pppuVar14 + -0x28069291) + (longlong)pwVar10) != *pwVar10)
        goto LAB_14002408c;
        pwVar10 = pwVar10 + 1;
        lVar7 = lVar7 + -1;
      } while (lVar7 != 0);
      uVar12 = 0;
    }
    else {
LAB_14002408c:
      pppuVar14 = &local_58;
      if (7 < uStack_b8) {
        pppuVar14 = local_68;
      }
      if (local_c0 == 8) {
        pwVar10 = L"ADVANCED";
        lVar7 = 8;
        do {
          if (*(wchar_t *)((longlong)(pppuVar14 + -0x28069293) + (longlong)pwVar10) != *pwVar10)
          goto LAB_1400240d1;
          pwVar10 = pwVar10 + 1;
          lVar7 = lVar7 + -1;
        } while (lVar7 != 0);
        uVar12 = 1;
      }
      else {
LAB_1400240d1:
        pppuVar14 = &local_58;
        if (7 < uStack_b8) {
          pppuVar14 = local_68;
        }
        if (local_c0 == 6) {
          pwVar10 = L"EXPERT";
          lVar7 = 6;
          do {
            if (*(wchar_t *)((longlong)(pppuVar14 + -0x28069296) + (longlong)pwVar10) != *pwVar10)
            goto LAB_140024119;
            pwVar10 = pwVar10 + 1;
            lVar7 = lVar7 + -1;
          } while (lVar7 != 0);
        }
        else {
LAB_140024119:
          pppuVar14 = &local_58;
          if (7 < uStack_b8) {
            pppuVar14 = local_68;
          }
          if (local_c0 == 6) {
            pwVar10 = L"MASTER";
            lVar7 = 6;
            do {
              if (*(wchar_t *)((longlong)(pppuVar14 + -0x28069298) + (longlong)pwVar10) != *pwVar10)
              goto LAB_14002415b;
              pwVar10 = pwVar10 + 1;
              lVar7 = lVar7 + -1;
            } while (lVar7 != 0);
            uVar12 = 3;
          }
          else {
LAB_14002415b:
            pppuVar14 = &local_58;
            if (7 < uStack_b8) {
              pppuVar14 = local_68;
            }
            if (local_c0 == 0xb) {
              pwVar10 = L"WORLD\'S END";
              lVar7 = 0xb;
              do {
                if (*(wchar_t *)((longlong)(pppuVar14 + -0x2806929a) + (longlong)pwVar10) !=
                    *pwVar10) goto LAB_14002419b;
                pwVar10 = pwVar10 + 1;
                lVar7 = lVar7 + -1;
              } while (lVar7 != 0);
              uVar12 = 4;
            }
            else {
LAB_14002419b:
              uVar12 = 5;
            }
          }
        }
      }
    }
    FUN_140002a40(&local_58);
  }
  switch(uVar12) {
  case 0:
    if (uVar16 != 0) break;
    pwVar15 = L"BASIC";
    FUN_14011de28(*(undefined8 *)(param_1 + 0x898));
    goto LAB_14002425c;
  case 1:
    if (uVar16 == 0) {
      pwVar15 = L"ADVANCED";
      FUN_14011de28(*(undefined8 *)(param_1 + 0x898));
      goto LAB_14002425c;
    }
    break;
  case 2:
    if (uVar16 == 0) {
      pwVar15 = L"EXPERT";
      FUN_14011de28(*(undefined8 *)(param_1 + 0x898));
      goto LAB_14002425c;
    }
    break;
  case 3:
    if (uVar16 == 0) {
      pwVar15 = L"MASTER";
      FUN_14011de28(*(undefined8 *)(param_1 + 0x898));
      goto LAB_14002425c;
    }
    break;
  case 4:
    pwVar15 = L"WORLD\'S END";
    goto switchD_1400241e5_default;
  case 5:
    break;
  default:
    goto switchD_1400241e5_default;
  }
  pwVar15 = L"ULTIMA";
switchD_1400241e5_default:
  FUN_14011de28(*(undefined8 *)(param_1 + 0x898));
  if (uVar16 == 0) {
LAB_14002425c:
    FUN_140116934(*(undefined8 *)(param_1 + 0x898),L"BASIC",1);
    FUN_140116934(*(undefined8 *)(param_1 + 0x898),L"ADVANCED",1);
    FUN_140116934(*(undefined8 *)(param_1 + 0x898),L"EXPERT",1);
    FUN_140116934(*(undefined8 *)(param_1 + 0x898),L"MASTER",1);
  }
  FUN_140116934(*(undefined8 *)(param_1 + 0x898),L"ULTIMA",1);
  FUN_140116934(*(undefined8 *)(param_1 + 0x898),L"WORLD\'S END",1);
  plVar1 = *(longlong **)(param_1 + 0x898);
  pcVar2 = *(code **)(*plVar1 + 0x168);
  local_c0 = local_c0 & 0xffffffffffff0000;
  FUN_140125218(&local_c0,pwVar15);
  (*pcVar2)(plVar1,&local_c0);
  Ordinal_9(&local_c0);
  return;
}


=== FUN_14011ef7c 14011ef7c

void FUN_14011ef7c(longlong param_1,int param_2,int param_3)

{
  undefined8 *puVar1;
  undefined8 *puVar2;
  
  if (*(int *)(param_1 + 0x90) != param_2) {
    puVar2 = *(undefined8 **)(param_1 + 0x130);
    *(int *)(param_1 + 0x90) = param_2;
    while (puVar2 != (undefined8 *)0x0) {
      puVar1 = puVar2 + 2;
      puVar2 = (undefined8 *)*puVar2;
      FUN_14011ef7c(*puVar1,param_2,0);
    }
    if (((param_3 != 0) && (*(longlong *)(param_1 + 0x118) != 0)) &&
       (*(longlong *)(*(longlong *)(param_1 + 0x118) + 0x40) != 0)) {
      (*(code *)PTR__guard_dispatch_icall_1402e8838)();
    }
  }
  return;
}


=== FUN_140023c80 140023c80

undefined8 FUN_140023c80(void)

{
  return 0x14034a1f8;
}


