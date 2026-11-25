=== FUN_14002a710 14002a710

void FUN_14002a710(undefined8 param_1)

{
  FUN_1400f7900();
  FUN_140023db0(param_1);
  return;
}


=== FUN_14002a730 14002a730

void FUN_14002a730(void)

{
  longlong *plVar1;
  longlong lVar2;
  HWND hwnd;
  
  plVar1 = (longlong *)FUN_14010423c();
  if (plVar1 != (longlong *)0x0) {
    lVar2 = (**(code **)(*plVar1 + 0xe8))(plVar1);
    if (lVar2 != 0) {
      hwnd = *(HWND *)(lVar2 + 0x40);
      goto LAB_14002a75a;
    }
  }
  hwnd = (HWND)0x0;
LAB_14002a75a:
  ShellExecuteW(hwnd,L"open",
                L"https://margrete.inonote.jp/#/basic-export?id=step1-譜面情報を設定する",
                (LPCWSTR)0x0,(LPCWSTR)0x0,1);
  return;
}


=== FUN_14002a790 14002a790

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Removing unreachable block (ram,0x00014002a900) */
/* WARNING: Type propagation algorithm not settling */

undefined8 FUN_14002a790(longlong param_1,longlong param_2,longlong *param_3)

{
  undefined8 uVar1;
  longlong *plVar2;
  code *pcVar3;
  int iVar4;
  longlong lVar5;
  wchar_t *pwVar6;
  undefined8 *******pppppppuVar7;
  undefined8 ******ppppppuVar8;
  undefined8 *******pppppppuVar9;
  undefined8 *******_Buf1;
  undefined8 ******ppppppuVar10;
  undefined8 *****pppppuVar11;
  undefined8 *****pppppuVar12;
  longlong lVar13;
  bool bVar14;
  bool bVar15;
  undefined1 auStack_148 [32];
  undefined8 *******local_128;
  undefined8 uStack_120;
  undefined8 *****local_118;
  undefined8 *****local_110;
  ulonglong local_108;
  undefined8 ******local_100;
  undefined8 uStack_f8;
  undefined8 ****local_f0;
  undefined8 ****ppppuStack_e8;
  undefined8 *******local_e0;
  undefined8 ******ppppppuStack_d8;
  undefined2 local_c8 [4];
  longlong local_c0;
  undefined8 *******local_b0;
  undefined8 *******local_a8;
  undefined8 ******ppppppuStack_a0;
  undefined8 *******local_98;
  undefined8 ******ppppppuStack_90;
  undefined8 ******local_88;
  undefined8 ******ppppppuStack_80;
  undefined8 *******local_78;
  undefined8 ******ppppppuStack_70;
  undefined8 ******local_68;
  undefined8 ******ppppppuStack_60;
  undefined8 *******local_58;
  undefined8 uStack_50;
  undefined8 ******local_48;
  ulonglong local_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_148;
  local_108 = local_108 & 0xffffffff00000000;
  if (param_2 != 0x3ef) {
    return 0;
  }
  if (param_3 == *(longlong **)(param_1 + 0x898)) {
    lVar5 = (**(code **)(**(longlong **)(param_1 + 0x898) + 0x160))();
    if (*(longlong *)(lVar5 + 8) == 0) {
      local_78 = (undefined8 *******)0x0;
      ppppppuStack_70 = (undefined8 ******)0x0;
      local_68 = (undefined8 ******)0x0;
      ppppppuStack_60 = (undefined8 ******)0x0;
      FUN_140003b50(&local_78,&DAT_14034796c,0);
      pppppppuVar7 = &local_78;
      bVar15 = true;
      bVar14 = false;
      ppppppuVar8 = &local_68;
      ppppppuVar10 = &ppppppuStack_60;
    }
    else {
      local_128 = (undefined8 *******)0x0;
      uStack_120 = 0;
      local_118 = (undefined8 *****)0x0;
      local_110 = (undefined8 *****)0x0;
      lVar13 = -1;
      do {
        lVar13 = lVar13 + 1;
      } while (*(short *)(*(longlong *)(lVar5 + 8) + lVar13 * 2) != 0);
      FUN_140003b50(&local_128);
      pppppppuVar7 = &local_128;
      bVar15 = false;
      bVar14 = true;
      ppppppuVar8 = &local_118;
      ppppppuVar10 = &local_110;
    }
    local_e0 = (undefined8 *******)*pppppppuVar7;
    ppppppuStack_d8 = pppppppuVar7[1];
    local_98 = (undefined8 *******)*pppppppuVar7;
    ppppppuStack_90 = pppppppuVar7[1];
    local_a8 = (undefined8 *******)pppppppuVar7[2];
    ppppppuStack_a0 = pppppppuVar7[3];
    local_88 = pppppppuVar7[2];
    ppppppuStack_80 = pppppppuVar7[3];
    *ppppppuVar8 = (undefined8 *****)0x0;
    *ppppppuVar10 = (undefined8 *****)0x7;
    *(undefined2 *)pppppppuVar7 = 0;
    if (bVar14) {
      FUN_140002a40(&local_128);
    }
    if (bVar15) {
      FUN_140002a40(&local_78);
    }
    pppppppuVar7 = &local_98;
    if ((undefined8 ******)0x7 < ppppppuStack_a0) {
      pppppppuVar7 = local_e0;
    }
    if (local_a8 == (undefined8 *******)0xb) {
      pwVar6 = L"WORLD\'S END";
      lVar5 = 0xb;
      do {
        if (*(wchar_t *)((longlong)pwVar6 + (longlong)(pppppppuVar7 + -0x2806929a)) != *pwVar6) {
          iVar4 = 1;
          if ((ushort)*(wchar_t *)((longlong)pwVar6 + (longlong)(pppppppuVar7 + -0x2806929a)) <
              (ushort)*pwVar6) {
            iVar4 = -1;
          }
          goto LAB_14002a92c;
        }
        pwVar6 = pwVar6 + 1;
        lVar5 = lVar5 + -1;
      } while (lVar5 != 0);
      iVar4 = 0;
LAB_14002a92c:
      bVar14 = iVar4 == 0;
      bVar15 = iVar4 != 0;
    }
    else {
      bVar14 = false;
      bVar15 = true;
    }
    FUN_140002a40(&local_98);
    FUN_14011ef7c(*(undefined8 *)(param_1 + 0x8a8),bVar14,1);
    FUN_14011ef7c(*(undefined8 *)(param_1 + 0x8b0),bVar15,1);
    return 0;
  }
  if (param_3 == *(longlong **)(param_1 + 0x970)) {
    uVar1 = *(undefined8 *)(param_1 + 0x8d8);
    lVar5 = (**(code **)(**(longlong **)(param_1 + 0x970) + 0x160))();
    FUN_14011ef7c(uVar1,*(int *)(lVar5 + 8) < 1,1);
    return 0;
  }
  if (param_3 == *(longlong **)(param_1 + 0x8e8)) {
    FUN_140023ea0(param_1,0);
    return 0;
  }
  if (param_3 != *(longlong **)(param_1 + 0x8d8)) {
    return 0;
  }
  lVar5 = (**(code **)(**(longlong **)(param_1 + 0x888) + 0x160))();
  if (*(longlong *)(lVar5 + 8) == 0) {
    local_100 = (undefined8 ******)0x0;
    uStack_f8 = 0;
    local_f0 = (undefined8 ****)0x0;
    ppppuStack_e8 = (undefined8 ****)0x0;
    FUN_140003b50(&local_100,&DAT_14034796c,0);
    pppppppuVar7 = &local_100;
    bVar15 = true;
    bVar14 = false;
    pppppuVar12 = &local_f0;
    pppppuVar11 = &ppppuStack_e8;
  }
  else {
    local_128 = (undefined8 *******)0x0;
    uStack_120 = 0;
    local_118 = (undefined8 *****)0x0;
    local_110 = (undefined8 *****)0x0;
    lVar13 = -1;
    do {
      lVar13 = lVar13 + 1;
    } while (*(short *)(*(longlong *)(lVar5 + 8) + lVar13 * 2) != 0);
    FUN_140003b50(&local_128);
    pppppppuVar7 = &local_128;
    bVar15 = false;
    bVar14 = true;
    pppppuVar12 = &local_118;
    pppppuVar11 = &local_110;
  }
  local_78 = (undefined8 *******)*pppppppuVar7;
  ppppppuStack_70 = pppppppuVar7[1];
  local_68 = pppppppuVar7[2];
  ppppppuStack_60 = pppppppuVar7[3];
  *pppppuVar12 = (undefined8 ****)0x0;
  pppppuVar12 = (undefined8 *****)0x7;
  *pppppuVar11 = (undefined8 ****)0x7;
  *(undefined2 *)pppppppuVar7 = 0;
  if (bVar14) {
    FUN_140002a40(&local_128);
  }
  if (bVar15) {
    FUN_140002a40(&local_100);
  }
  local_58 = (undefined8 *******)0x0;
  uStack_50 = 0;
  local_48 = (undefined8 ******)0x0;
  local_40 = 0;
  FUN_140003b50(&local_58,&DAT_1403496c8,4);
  if (local_68 < local_48) {
LAB_14002ac0f:
    lVar5 = (**(code **)(**(longlong **)(param_1 + 0x8d8) + 0x160))();
    ppppppuVar10 = local_48;
    ppppppuVar8 = local_68;
    if (*(short *)(lVar5 + 8) == 0) goto LAB_14002ad8b;
    plVar2 = *(longlong **)(param_1 + 0x888);
    local_e0 = *(undefined8 ********)(*plVar2 + 0x168);
    if ((undefined8 ******)(0x7ffffffffffffffeU - (longlong)local_48) < local_68) {
                    /* WARNING: Subroutine does not return */
      FUN_140002600();
    }
    local_b0 = &local_58;
    if (7 < local_40) {
      local_b0 = local_58;
    }
    local_a8 = &local_78;
    if ((undefined8 ******)0x7 < ppppppuStack_60) {
      local_a8 = local_78;
    }
    local_128 = (undefined8 *******)0x0;
    uStack_120 = 0;
    local_118 = (undefined8 *****)0x0;
    local_110 = (undefined8 *****)0x0;
    pppppuVar11 = (undefined8 *****)((longlong)local_48 + (longlong)local_68);
    pppppppuVar7 = &local_128;
    if ((undefined8 *****)0x7 < pppppuVar11) {
      pppppuVar12 = (undefined8 *****)((ulonglong)pppppuVar11 | 7);
      if (pppppuVar12 < (undefined8 *****)0x7fffffffffffffff) {
        if (pppppuVar12 < (undefined8 *****)0xa) {
          pppppuVar12 = (undefined8 *****)0xa;
        }
      }
      else {
        pppppuVar12 = (undefined8 *****)0x7ffffffffffffffe;
      }
      local_108 = (longlong)pppppuVar12 + 1;
      pppppppuVar7 = (undefined8 *******)FUN_140002760(&local_128,&local_108);
      local_128 = pppppppuVar7;
    }
    local_118 = pppppuVar11;
    local_110 = pppppuVar12;
    FUN_1402d2760(pppppppuVar7,local_b0,(longlong)ppppppuVar10 * 2);
    FUN_1402d2760((longlong)ppppppuVar10 * 2 + (longlong)pppppppuVar7,local_a8,
                  (longlong)ppppppuVar8 * 2);
    *(undefined2 *)((longlong)pppppppuVar7 + (longlong)pppppuVar11 * 2) = 0;
    pppppppuVar7 = &local_128;
    if ((undefined8 *****)0x7 < local_110) {
      pppppppuVar7 = local_128;
    }
    local_c8[0] = 8;
    local_c0 = Ordinal_2(pppppppuVar7);
    if ((local_c0 == 0) && (pppppppuVar7 != (undefined8 *******)0x0)) {
                    /* WARNING: Subroutine does not return */
      FUN_14029d830(0x8007000e);
    }
    COleVariant(&local_100,local_c8);
    (*(code *)local_e0)(plVar2,&local_100);
    Ordinal_9(&local_100);
    Ordinal_9(local_c8);
  }
  else {
    pppppppuVar7 = &local_78;
    if ((undefined8 ******)0x7 < ppppppuStack_60) {
      pppppppuVar7 = local_78;
    }
    pppppppuVar9 = &local_58;
    if (7 < local_40) {
      pppppppuVar9 = local_58;
    }
    _Buf1 = &local_58;
    if (7 < local_40) {
      _Buf1 = local_58;
    }
    iVar4 = memcmp(_Buf1,pppppppuVar7,
                   (longlong)pppppppuVar9 + ((longlong)local_48 * 2 - (longlong)_Buf1));
    if (iVar4 != 0) goto LAB_14002ac0f;
    lVar5 = (**(code **)(**(longlong **)(param_1 + 0x8d8) + 0x160))();
    if (*(short *)(lVar5 + 8) != 0) goto LAB_14002ad8b;
    plVar2 = *(longlong **)(param_1 + 0x888);
    pcVar3 = *(code **)(*plVar2 + 0x168);
    local_128 = (undefined8 *******)0x0;
    uStack_120 = 0;
    local_118 = (undefined8 *****)0x0;
    local_110 = (undefined8 *****)0x0;
    if (local_68 < local_48) {
                    /* WARNING: Subroutine does not return */
      FUN_140008620();
    }
    lVar5 = -1;
    if ((longlong)local_68 - (longlong)local_48 != -1) {
      lVar5 = (longlong)local_68 - (longlong)local_48;
    }
    pppppppuVar7 = &local_78;
    if ((undefined8 ******)0x7 < ppppppuStack_60) {
      pppppppuVar7 = local_78;
    }
    FUN_140003b50(&local_128,(void *)((longlong)pppppppuVar7 + (longlong)local_48 * 2),lVar5);
    pppppppuVar7 = &local_128;
    if ((undefined8 *****)0x7 < local_110) {
      pppppppuVar7 = local_128;
    }
    local_e0 = (undefined8 *******)CONCAT62(local_e0._2_6_,8);
    ppppppuStack_d8 = (undefined8 ******)Ordinal_2(pppppppuVar7);
    if ((ppppppuStack_d8 == (undefined8 ******)0x0) && (pppppppuVar7 != (undefined8 *******)0x0)) {
                    /* WARNING: Subroutine does not return */
      FUN_14029d830(0x8007000e);
    }
    COleVariant(local_c8,&local_e0);
    (*pcVar3)(plVar2,local_c8);
    Ordinal_9(local_c8);
    Ordinal_9(&local_e0);
  }
  FUN_140002a40(&local_128);
LAB_14002ad8b:
  FUN_140002a40(&local_58);
  FUN_140002a40(&local_78);
  return 0;
}


