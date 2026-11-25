=== FUN_140093a90 140093a90

undefined8
FUN_140093a90(longlong param_1,int param_2,int param_3,int param_4,float param_5,undefined8 param_6,
             longlong param_7)

{
  longlong lVar1;
  undefined8 *puVar2;
  WPARAM wParam;
  int local_18;
  int local_14;
  int local_10;
  int local_c;
  
  lVar1 = *(longlong *)(param_1 + 8);
  if (lVar1 == 0) {
    return 0;
  }
  puVar2 = (undefined8 *)(lVar1 + 0x28);
  local_18 = (int)((float)param_2 * param_5);
  local_14 = (int)((float)param_3 * param_5);
  local_10 = (int)((float)(param_2 + param_4) * param_5);
  local_c = (int)((float)(param_3 + 0x22) * param_5);
  if (7 < *(ulonglong *)(lVar1 + 0x40)) {
    puVar2 = (undefined8 *)*puVar2;
  }
  wParam = 0;
  (**(code **)(*(longlong *)(param_1 + 0x10) + 0x2c8))
            ((longlong *)(param_1 + 0x10),puVar2,0x50010003,&local_18,param_6,0);
  SendMessageW(*(HWND *)(param_1 + 0x50),0xf1,
               (ulonglong)**(byte **)(*(longlong *)(param_1 + 8) + 0x48),0);
  if (param_7 != 0) {
    wParam = *(WPARAM *)(param_7 + 8);
  }
  SendMessageW(*(HWND *)(param_1 + 0x50),0x30,wParam,1);
  return 0x22;
}


=== FUN_140093ba0 140093ba0

ulonglong FUN_140093ba0(longlong param_1,int param_2,longlong param_3)

{
  ulonglong in_RAX;
  
  if ((*(longlong *)(param_1 + 8) == 0) || (param_2 != 0x111)) {
    return in_RAX & 0xffffffffffffff00;
  }
  if (param_1 == -0x10) {
    return (ulonglong)(param_3 == 0);
  }
  return CONCAT71((int7)((ulonglong)*(longlong *)(param_1 + 0x50) >> 8),
                  param_3 == *(longlong *)(param_1 + 0x50));
}


=== FUN_140093bd0 140093bd0

LRESULT FUN_140093bd0(longlong param_1)

{
  LRESULT LVar1;
  
  if (*(longlong *)(param_1 + 8) == 0) {
    return 0;
  }
                    /* WARNING: Could not recover jumptable at 0x000140093be9. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  LVar1 = SendMessageW(*(HWND *)(param_1 + 0x50),0xf0,0,0);
  return LVar1;
}


=== FUN_140093c40 140093c40

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8
FUN_140093c40(longlong param_1,int param_2,int param_3,int param_4,float param_5,ulonglong param_6,
             longlong param_7)

{
  longlong lVar1;
  undefined8 uVar2;
  undefined8 *puVar3;
  WPARAM wParam;
  wchar_t **ppwVar4;
  WPARAM WVar5;
  int *lParam;
  int iVar6;
  int iVar7;
  int iVar8;
  undefined1 auStack_178 [32];
  undefined8 local_158;
  int *local_150;
  ulonglong local_148;
  undefined4 local_140;
  undefined8 local_138;
  int local_128;
  int iStack_124;
  int local_120;
  int local_11c;
  ulonglong local_110;
  int local_108;
  int local_104;
  wchar_t *local_f8 [20];
  wchar_t *local_58 [4];
  
  local_58[0] = (wchar_t *)(DAT_1403f19c0 ^ (ulonglong)auStack_178);
  lVar1 = *(longlong *)(param_1 + 8);
  wParam = 0;
  if (lVar1 == 0) {
    uVar2 = 0;
  }
  else {
    puVar3 = (undefined8 *)(lVar1 + 0x28);
    local_128 = (int)((float)param_2 * param_5);
    iStack_124 = (int)((float)param_3 * param_5);
    param_2 = param_2 - (int)((double)param_4 * _DAT_140398810);
    iVar6 = (int)((float)param_2 * param_5);
    local_11c = (int)((float)(param_3 + 0x22) * param_5);
    if (7 < *(ulonglong *)(lVar1 + 0x40)) {
      puVar3 = (undefined8 *)*puVar3;
    }
    local_150 = (int *)((ulonglong)local_150 & 0xffffffff00000000);
    local_158 = param_6;
    local_120 = iVar6;
    local_104 = iVar6;
    (**(code **)(*(longlong *)(param_1 + 0x10) + 0x2c8))
              (param_1 + 0x10,puVar3,0x50000200,&local_128);
    WVar5 = 0;
    if (param_7 != 0) {
      WVar5 = *(WPARAM *)(param_7 + 8);
    }
    SendMessageW(*(HWND *)(param_1 + 0x50),0x30,WVar5,1);
    local_138 = 0;
    local_140 = 0;
    local_150 = &local_128;
    local_148 = param_6;
    local_158._0_4_ = 0x50012000;
    iVar7 = (int)((float)(param_3 + 5) * param_5);
    local_120 = (int)((float)(param_2 + 0x50) * param_5);
    iVar8 = (int)((float)(param_3 + 0x1d) * param_5);
    local_128 = iVar6;
    iStack_124 = iVar7;
    local_11c = iVar8;
    local_108 = local_120;
    (**(code **)(*(longlong *)(param_1 + 0x1e0) + 0xb0))
              ((longlong *)(param_1 + 0x1e0),0x200,L"Edit",0);
    WVar5 = 0;
    if (param_7 != 0) {
      WVar5 = *(WPARAM *)(param_7 + 8);
    }
    SendMessageW(*(HWND *)(param_1 + 0x220),0x30,WVar5,1);
    local_128 = local_104;
    local_158 = (ulonglong)local_158._4_4_ << 0x20;
    local_120 = (int)((float)(param_2 + 0x14) * param_5);
    iStack_124 = iVar7;
    local_11c = iVar8;
    (**(code **)(*(longlong *)(param_1 + 0x2c8) + 0x2c8))
              ((longlong *)(param_1 + 0x2c8),0x500000b6,&local_128,param_6);
    SendMessageW(*(HWND *)(param_1 + 0x308),0x46f,0,999);
    SendMessageW(*(HWND *)(param_1 + 0x308),0x471,0,
                 (longlong)**(int **)(*(longlong *)(param_1 + 8) + 0x48));
    local_128 = local_108;
    local_150 = (int *)((ulonglong)local_150 & 0xffffffff00000000);
    local_158 = param_6;
    local_120 = (int)((float)(param_2 + 0x6e) * param_5);
    iStack_124 = iVar7;
    local_11c = iVar8;
    (**(code **)(*(longlong *)(param_1 + 0x680) + 0x2c8))
              ((longlong *)(param_1 + 0x680),&DAT_14038a888,0x50000201,&local_128);
    WVar5 = 0;
    if (param_7 != 0) {
      WVar5 = *(WPARAM *)(param_7 + 8);
    }
    SendMessageW(*(HWND *)(param_1 + 0x6c0),0x30,WVar5,1);
    local_138 = 0;
    local_150 = &local_128;
    local_140 = 0;
    local_148 = param_6;
    local_158._0_4_ = 0x50012000;
    local_128 = (int)((float)(param_2 + 0x6e) * param_5);
    local_120 = (int)((float)(param_2 + 0xaa) * param_5);
    iStack_124 = iVar7;
    local_11c = iVar8;
    local_108 = local_128;
    (**(code **)(*(longlong *)(param_1 + 0x3b8) + 0xb0))
              ((longlong *)(param_1 + 0x3b8),0x200,L"Edit",0);
    WVar5 = 0;
    if (param_7 != 0) {
      WVar5 = *(WPARAM *)(param_7 + 8);
    }
    SendMessageW(*(HWND *)(param_1 + 0x3f8),0x30,WVar5,1);
    local_128 = local_108;
    local_158 = (ulonglong)local_158._4_4_ << 0x20;
    local_120 = (int)((float)(param_2 + 0x82) * param_5);
    iStack_124 = iVar7;
    local_11c = iVar8;
    (**(code **)(*(longlong *)(param_1 + 0x4a0) + 0x2c8))
              ((longlong *)(param_1 + 0x4a0),0x500000b6,&local_128,param_6);
    SendMessageW(*(HWND *)(param_1 + 0x4e0),0x46f,0,0x780);
    SendMessageW(*(HWND *)(param_1 + 0x4e0),0x471,0,
                 (longlong)*(int *)(*(longlong *)(*(longlong *)(param_1 + 8) + 0x48) + 4));
    local_150 = (int *)((ulonglong)local_150 & 0xffffffff00000000);
    local_158 = param_6;
    local_128 = (int)((float)(param_2 + 0xaa) * param_5);
    local_120 = (int)((float)(param_2 + 0xb4) * param_5);
    iStack_124 = iVar7;
    local_11c = iVar8;
    (**(code **)(*(longlong *)(param_1 + 0x768) + 0x2c8))
              ((longlong *)(param_1 + 0x768),&DAT_140348c8c,0x50000201,&local_128);
    WVar5 = 0;
    if (param_7 != 0) {
      WVar5 = *(WPARAM *)(param_7 + 8);
    }
    SendMessageW(*(HWND *)(param_1 + 0x7a8),0x30,WVar5,1);
    local_158 = local_158 & 0xffffffff00000000;
    local_128 = (int)((float)(param_2 + 0xb4) * param_5);
    local_120 = (int)((float)(param_2 + 0xf0) * param_5);
    iStack_124 = iVar7;
    local_11c = iVar8;
    (**(code **)(*(longlong *)(param_1 + 0x590) + 0x2c8))
              ((longlong *)(param_1 + 0x590),0x50010003,&local_128,param_6);
    if (param_7 != 0) {
      wParam = *(WPARAM *)(param_7 + 8);
    }
    SendMessageW(*(HWND *)(param_1 + 0x5d0),0x30,wParam,1);
    local_f8[0] = L"1";
    ppwVar4 = local_f8;
    local_f8[1] = L"2";
    local_f8[2] = L"3";
    local_f8[3] = L"4";
    local_f8[4] = L"8";
    local_f8[5] = L"12";
    local_f8[6] = L"16";
    local_f8[7] = L"24";
    local_f8[8] = L"32";
    local_f8[9] = L"48";
    local_f8[10] = L"64";
    local_f8[0xb] = L"96";
    local_f8[0xc] = L"128";
    local_f8[0xd] = L"192";
    local_f8[0xe] = L"240 *";
    local_f8[0xf] = L"384";
    local_f8[0x10] = L"480 *";
    local_f8[0x11] = L"640 *";
    local_f8[0x12] = L"960 *";
    local_f8[0x13] = L"1920 *";
    do {
      SendMessageW(*(HWND *)(param_1 + 0x5d0),0x143,0,(LPARAM)*ppwVar4);
      ppwVar4 = ppwVar4 + 1;
    } while (ppwVar4 != local_f8 + 0x14);
    FUN_140005450(&local_128,*(undefined4 *)(*(longlong *)(*(longlong *)(param_1 + 8) + 0x48) + 8));
    lParam = &local_128;
    if (7 < local_110) {
      lParam = (int *)CONCAT44(iStack_124,local_128);
    }
    SendMessageW(*(HWND *)(param_1 + 0x5d0),0x14d,0xffffffffffffffff,(LPARAM)lParam);
    FUN_140002a40(&local_128);
    uVar2 = 0x26;
  }
  return uVar2;
}


=== FUN_1400942e0 1400942e0

ulonglong FUN_1400942e0(longlong param_1,int param_2,longlong param_3)

{
  ulonglong in_RAX;
  longlong lVar1;
  longlong lVar2;
  
  if ((*(longlong *)(param_1 + 8) == 0) || (param_2 != 0x111)) {
    return in_RAX & 0xffffffffffffff00;
  }
  lVar1 = 0;
  if (param_1 == -0x1e0) {
    lVar2 = 0;
  }
  else {
    lVar2 = *(longlong *)(param_1 + 0x220);
  }
  if (param_3 != lVar2) {
    if (param_1 == -0x3b8) {
      lVar2 = 0;
    }
    else {
      lVar2 = *(longlong *)(param_1 + 0x3f8);
    }
    if (param_3 != lVar2) {
      if (param_1 != -0x590) {
        lVar1 = *(longlong *)(param_1 + 0x5d0);
      }
      return CONCAT71((int7)((ulonglong)lVar1 >> 8),param_3 == lVar1);
    }
  }
  return 1;
}


=== FUN_140094340 140094340

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

int FUN_140094340(longlong param_1)

{
  int *piVar1;
  int iVar2;
  LRESULT LVar3;
  longlong *plVar4;
  LRESULT LVar5;
  int iVar6;
  undefined1 auStack_48 [32];
  longlong local_28;
  ulonglong local_20;
  
  local_20 = DAT_1403f19c0 ^ (ulonglong)auStack_48;
  if (*(longlong *)(param_1 + 8) == 0) {
    iVar6 = 0;
  }
  else {
    LVar3 = SendMessageW(*(HWND *)(param_1 + 0x308),0x472,0,0);
    local_28 = 0;
    plVar4 = (longlong *)FUN_140101490();
    if (plVar4 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
      FUN_140005e10(0x80004005);
    }
    local_28 = (**(code **)(*plVar4 + 0x18))(plVar4);
    local_28 = local_28 + 0x18;
    FUN_1400f634c(param_1 + 0x590,&local_28);
    LVar5 = SendMessageW(*(HWND *)(param_1 + 0x4e0),0x472,0,0);
    iVar2 = FUN_1402a8c84(local_28);
    iVar6 = (int)LVar3 * 0x780 + (int)(((double)(int)LVar5 / (double)iVar2) * DAT_140398750);
    LOCK();
    piVar1 = (int *)(local_28 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_28 + -0x18) + 8))();
    }
  }
  return iVar6;
}


=== FUN_1400951c0 1400951c0

undefined8 * FUN_1400951c0(undefined8 *param_1,undefined8 *param_2)

{
  undefined8 uVar1;
  undefined8 *puVar2;
  
  puVar2 = (undefined8 *)FUN_1400f3188(0x860);
  if (puVar2 == (undefined8 *)0x0) {
    puVar2 = (undefined8 *)0x0;
  }
  else {
    *puVar2 = 0;
    puVar2[1] = 0;
    *(undefined4 *)(puVar2 + 1) = 1;
    *(undefined4 *)((longlong)puVar2 + 0xc) = 1;
    *puVar2 = std::_Ref_count_obj2<UIBeat>::vftable;
    uVar1 = *param_2;
    puVar2[2] = UIBeat::vftable;
    puVar2[3] = 0;
    CWnd::CWnd((CWnd *)(puVar2 + 4));
    *(undefined ***)(puVar2 + 4) = CDarkStatic::vftable;
    CWnd::CWnd((CWnd *)(puVar2 + 0x21));
    *(undefined ***)(puVar2 + 0x21) = CDarkStatic::vftable;
    CWnd::CWnd((CWnd *)(puVar2 + 0x3e));
    *(undefined ***)(puVar2 + 0x3e) = CDarkEdit::vftable;
    CWnd::CWnd((CWnd *)(puVar2 + 0x5b));
    *(undefined ***)(puVar2 + 0x5b) = CDarkSpinButtonCtrl::vftable;
    *(undefined4 *)(puVar2 + 0x78) = 0;
    CWnd::CWnd((CWnd *)(puVar2 + 0x79));
    *(undefined ***)(puVar2 + 0x79) = CDarkEdit::vftable;
    CWnd::CWnd((CWnd *)(puVar2 + 0x96));
    *(undefined ***)(puVar2 + 0x96) = CDarkSpinButtonCtrl::vftable;
    *(undefined4 *)(puVar2 + 0xb3) = 0;
    CWnd::CWnd((CWnd *)(puVar2 + 0xb4));
    *(undefined ***)(puVar2 + 0xb4) = CDarkComboBox::vftable;
    *(undefined1 *)(puVar2 + 0xd1) = 0;
    CWnd::CWnd((CWnd *)(puVar2 + 0xd2));
    *(undefined ***)(puVar2 + 0xd2) = CDarkStatic::vftable;
    CWnd::CWnd((CWnd *)(puVar2 + 0xef));
    *(undefined ***)(puVar2 + 0xef) = CDarkStatic::vftable;
    puVar2[3] = uVar1;
  }
  *param_1 = 0;
  param_1[1] = 0;
  *param_1 = puVar2 + 2;
  param_1[1] = puVar2;
  return param_1;
}


