=== FUN_14003d380 14003d380

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 * FUN_14003d380(undefined8 *param_1,undefined8 param_2,longlong param_3)

{
  CWnd *pCVar1;
  longlong *plVar2;
  undefined8 *puVar3;
  HINSTANCE hInstance;
  BOOL BVar4;
  int iVar5;
  longlong lVar6;
  HBRUSH pHVar7;
  undefined1 auStack_c8 [32];
  CWnd *local_a8;
  CWnd *local_a0;
  undefined8 *local_98;
  tagWNDCLASSW local_88;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_c8;
  local_98 = param_1;
  FUN_140102524(param_1,0x202,param_2);
  *(undefined1 *)(param_1 + 0x2e) = 1;
  param_1[0x2f] = 0;
  param_1[0x30] = 0;
  param_1[0x31] = 0;
  *(undefined1 *)(param_1 + 0x32) = 1;
  param_1[0x33] = 0;
  param_1[0x34] = 0;
  *param_1 = CDialogInsertScriptSlide::vftable;
  FUN_1400b7f00(param_1 + 0x35);
  pCVar1 = (CWnd *)(param_1 + 0x68);
  local_a0 = pCVar1;
  CWnd::CWnd(pCVar1);
  *(undefined ***)pCVar1 = CStatic::vftable;
  pCVar1 = (CWnd *)(param_1 + 0x85);
  local_a0 = pCVar1;
  CWnd::CWnd(pCVar1);
  *(undefined ***)pCVar1 = CMargreteScriptControlPanelWnd::vftable;
  param_1[0xa2] = L"MargreteScriptCtpnlWnd";
  plVar2 = param_1 + 0xa3;
  *plVar2 = 0;
  param_1[0xa4] = 0;
  local_a8 = (CWnd *)plVar2;
  lVar6 = FUN_1400f3188(0x50);
  *(longlong *)lVar6 = lVar6;
  *(longlong *)(lVar6 + 8) = lVar6;
  *(longlong *)(lVar6 + 0x10) = lVar6;
  *(undefined2 *)(lVar6 + 0x18) = 0x101;
  *plVar2 = lVar6;
  *(undefined4 *)(param_1 + 0xa5) = 0;
  *(undefined1 *)((longlong)param_1 + 0x52c) = 0;
  lVar6 = FUN_1401297ac();
  hInstance = *(HINSTANCE *)(lVar6 + 0x10);
  BVar4 = GetClassInfoW(hInstance,(LPCWSTR)param_1[0xa2],&local_88);
  if (BVar4 == 0) {
    local_88.style = 0xb;
    local_88.lpfnWndProc = (WNDPROC)FUN_1400f3c24();
    local_88.cbClsExtra = 0;
    local_88.cbWndExtra = 0;
    local_88.hIcon = (HICON)0x0;
    local_88.hInstance = hInstance;
    FUN_1401297ac();
    local_88.hCursor = LoadCursorW((HINSTANCE)0x0,(LPCWSTR)0x7f00);
    if (DAT_1403f2ce8 == (HBRUSH)0x0) {
      pHVar7 = CreateSolidBrush(0x1f1f1f);
      Attach(&PTR_vftable_1403f2ce0,pHVar7);
    }
    local_88.lpszMenuName = (LPCWSTR)0x0;
    local_88.lpszClassName = (LPCWSTR)param_1[0xa2];
    local_88.hbrBackground = DAT_1403f2ce8;
    iVar5 = FUN_1400f3e4c(&local_88);
    if (iVar5 == 0) {
                    /* WARNING: Subroutine does not return */
      FUN_1400fcdf8();
    }
  }
  pCVar1 = (CWnd *)(param_1 + 0xa6);
  local_a8 = pCVar1;
  CWnd::CWnd(pCVar1);
  *(undefined ***)pCVar1 = CStatic::vftable;
  pCVar1 = (CWnd *)(param_1 + 0xc3);
  local_a8 = pCVar1;
  CWnd::CWnd(pCVar1);
  *(undefined ***)pCVar1 = CDarkComboBox::vftable;
  *(undefined1 *)(param_1 + 0xe0) = 0;
  param_1[0xe1] = 0;
  param_1[0xe2] = 0;
  param_1[0xe3] = 0;
  param_1[0xe4] = 0;
  param_1[0xe5] = 7;
  *(undefined2 *)(param_1 + 0xe2) = 0;
  puVar3 = param_1 + 0xe6;
  *puVar3 = 0;
  param_1[0xe7] = 0;
  param_1[0xe8] = 0;
  param_1[0xe9] = 7;
  *(undefined2 *)puVar3 = 0;
  param_1[0xea] = 0;
  param_1[0xeb] = 0;
  param_1[0xec] = 0;
  param_1[0xed] = 0;
  param_1[0xee] = 0;
  param_1[0xef] = 0;
  if (param_3 != 0) {
    lVar6 = -1;
    do {
      lVar6 = lVar6 + 1;
    } while (*(short *)(param_3 + lVar6 * 2) != 0);
    FUN_14000cf80(puVar3,param_3);
  }
  return param_1;
}


=== FUN_1400c5a30 1400c5a30

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 *
FUN_1400c5a30(longlong param_1,undefined8 *param_2,undefined8 *param_3,undefined4 param_4,
             int param_5)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  undefined8 uVar4;
  longlong lVar5;
  longlong lVar6;
  undefined4 uVar7;
  undefined8 *puVar8;
  longlong *plVar9;
  longlong *plVar10;
  longlong *plVar11;
  longlong *plVar12;
  longlong *plVar13;
  bool bVar14;
  undefined1 auStack_e8 [32];
  longlong *local_c8;
  longlong *plStack_c0;
  undefined4 local_b8;
  undefined8 *local_b0;
  longlong local_a8;
  undefined8 *local_a0;
  longlong *plStack_98;
  undefined8 local_90;
  longlong *local_78;
  longlong *plStack_70;
  longlong *local_68;
  longlong *plStack_60;
  longlong *local_58;
  longlong *plStack_50;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_e8;
  local_c8 = (longlong *)param_3[1];
  local_58 = (longlong *)*param_3;
  if ((ulonglong)(((longlong)local_c8 - (longlong)local_58) / 0xc) < 2) {
    *param_2 = 0;
    param_2[1] = 0;
  }
  else {
    local_78 = (longlong *)0x0;
    plStack_70 = (longlong *)0x0;
    local_68 = (longlong *)0x0;
    plStack_60 = (longlong *)0x0;
    plVar11 = (longlong *)0x0;
    plVar9 = (longlong *)0x0;
    plVar12 = (longlong *)0x0;
    plVar13 = plVar11;
    local_b8 = param_4;
    local_b0 = param_2;
    local_a8 = param_1;
    if (local_58 != local_c8) {
      do {
        puVar8 = (undefined8 *)FUN_14004cee0();
        plVar10 = (longlong *)*puVar8;
        plVar11 = (longlong *)puVar8[1];
        *puVar8 = 0;
        puVar8[1] = 0;
        local_68 = plVar10;
        plStack_60 = plVar11;
        if (plVar12 != (longlong *)0x0) {
          LOCK();
          plVar1 = plVar12 + 1;
          lVar5 = *plVar1;
          *(int *)plVar1 = (int)*plVar1 + -1;
          UNLOCK();
          if ((int)lVar5 == 1) {
            (**(code **)*plVar12)(plVar12);
            LOCK();
            piVar2 = (int *)((longlong)plVar12 + 0xc);
            iVar3 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar3 == 1) {
              (**(code **)(*plVar12 + 8))(plVar12);
            }
          }
        }
        plVar12 = plStack_98;
        if (plStack_98 != (longlong *)0x0) {
          LOCK();
          plVar1 = plStack_98 + 1;
          lVar5 = *plVar1;
          *(int *)plVar1 = (int)*plVar1 + -1;
          UNLOCK();
          if ((int)lVar5 == 1) {
            (**(code **)*plStack_98)(plStack_98);
            LOCK();
            piVar2 = (int *)((longlong)plVar12 + 0xc);
            iVar3 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar3 == 1) {
              (**(code **)(*plVar12 + 8))(plVar12);
            }
          }
        }
        lVar5 = *(longlong *)(local_a8 + 0x180);
        piVar2 = (int *)(lVar5 + 0x418);
        *piVar2 = *piVar2 + 1;
        *(undefined4 *)(plVar10 + 4) = *(undefined4 *)(lVar5 + 0x418);
        *(undefined4 *)((longlong)plVar10 + 0x24) = 6;
        uVar7 = 3;
        if (plVar9 == (longlong *)0x0) {
          uVar7 = 1;
        }
        *(undefined4 *)(plVar10 + 5) = uVar7;
        *(int *)(plVar10 + 7) = (int)*local_58;
        *(undefined4 *)((longlong)plVar10 + 0x3c) = *(undefined4 *)((longlong)local_58 + 4);
        *(int *)((longlong)plVar10 + 0x4c) = param_5 + (int)local_58[1];
        *(undefined4 *)(plVar10 + 10) = local_b8;
        if (plVar9 == (longlong *)0x0) {
          lVar5 = *(longlong *)(local_a8 + 0x180);
          plVar10[0xe] = 0;
          plVar9 = (longlong *)plVar10[0xf];
          plVar10[0xf] = 0;
          if (plVar9 != (longlong *)0x0) {
            LOCK();
            piVar2 = (int *)((longlong)plVar9 + 0xc);
            iVar3 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar3 == 1) {
              (**(code **)(*plVar9 + 8))();
            }
          }
          puVar8 = *(undefined8 **)(lVar5 + 0x330);
          if (puVar8 == *(undefined8 **)(lVar5 + 0x338)) {
            FUN_1400207a0(lVar5 + 0x328,puVar8,&local_68);
            plVar9 = local_68;
            plVar11 = plStack_60;
          }
          else {
            *puVar8 = 0;
            puVar8[1] = 0;
            if (plVar11 != (longlong *)0x0) {
              LOCK();
              *(int *)(plVar11 + 1) = (int)plVar11[1] + 1;
              UNLOCK();
            }
            *puVar8 = plVar10;
            puVar8[1] = plVar11;
            *(longlong *)(lVar5 + 0x330) = *(longlong *)(lVar5 + 0x330) + 0x10;
            plVar9 = plVar10;
          }
          if (plVar11 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar11 + 1) = (int)plVar11[1] + 1;
            UNLOCK();
          }
          plVar10 = plVar9;
          plVar12 = plVar11;
          local_78 = plVar9;
          plStack_70 = plVar11;
          if (plVar13 != (longlong *)0x0) {
            LOCK();
            plVar1 = plVar13 + 1;
            lVar5 = *plVar1;
            *(int *)plVar1 = (int)*plVar1 + -1;
            UNLOCK();
            if ((int)lVar5 == 1) {
              (**(code **)*plVar13)(plVar13);
              LOCK();
              piVar2 = (int *)((longlong)plVar13 + 0xc);
              iVar3 = *piVar2;
              *piVar2 = *piVar2 + -1;
              UNLOCK();
              if (iVar3 == 1) {
                (**(code **)(*plVar13 + 8))(plVar13);
              }
            }
          }
        }
        else {
          FUN_140047610(plVar9,&local_68);
          plVar10 = local_68;
          plVar12 = plStack_60;
          plVar11 = plVar13;
        }
        local_58 = (longlong *)((longlong)local_58 + 0xc);
        plVar13 = plVar11;
      } while (local_58 != local_c8);
      if (plVar10 != (longlong *)0x0) {
        *(undefined4 *)(plVar10 + 5) = 5;
      }
      bVar14 = plVar9 != (longlong *)0x0;
      plVar9 = (longlong *)0x0;
      if (bVar14) {
        local_c8 = (longlong *)FUN_1400f3188(0x40);
        if (local_c8 == (longlong *)0x0) {
          plVar9 = (longlong *)0x0;
        }
        else {
          *local_c8 = 0;
          local_c8[1] = 0;
          *(undefined4 *)(local_c8 + 1) = 1;
          *(undefined4 *)((longlong)local_c8 + 0xc) = 1;
          *local_c8 = (longlong)std::_Ref_count_obj2<UndoActionNoteInsert>::vftable;
          local_c8[2] = 0;
          local_c8[3] = 0;
          local_c8[4] = 0;
          local_c8[5] = 0;
          local_c8[6] = 0;
          local_c8[7] = 0;
          *(undefined1 *)(local_c8 + 3) = 0;
          local_c8[2] = (longlong)UndoActionNoteInsert::vftable;
          local_c8[4] = 0;
          local_c8[5] = 0;
          local_c8[6] = 0;
          local_c8[7] = 0;
          plVar9 = local_c8;
        }
        plVar11 = plVar9 + 2;
        local_58 = plVar11;
        plStack_50 = plVar9;
        FUN_1400f01f0(plVar11,&local_78);
        lVar6 = local_a8;
        lVar5 = *(longlong *)(local_a8 + 400);
        if (plVar9 != (longlong *)0x0) {
          LOCK();
          *(int *)(plVar9 + 1) = (int)plVar9[1] + 1;
          UNLOCK();
        }
        local_c8 = plVar11;
        plStack_c0 = plVar9;
        if (((plVar11 != (longlong *)0x0) && (0 < *(int *)(lVar5 + 0x10))) &&
           ((char)plVar9[3] == '\0')) {
          *(undefined1 *)(plVar9 + 3) = 1;
          puVar8 = *(undefined8 **)(lVar5 + 0x30);
          if (puVar8 == *(undefined8 **)(lVar5 + 0x38)) {
            FUN_140020c00(lVar5 + 0x28,puVar8,&local_c8);
          }
          else {
            *puVar8 = 0;
            puVar8[1] = 0;
            if (plVar9 != (longlong *)0x0) {
              LOCK();
              *(int *)(plVar9 + 1) = (int)plVar9[1] + 1;
              UNLOCK();
            }
            *puVar8 = plVar11;
            puVar8[1] = plVar9;
            *(longlong *)(lVar5 + 0x30) = *(longlong *)(lVar5 + 0x30) + 0x10;
          }
        }
        plVar11 = plStack_c0;
        if (plStack_c0 != (longlong *)0x0) {
          LOCK();
          plVar13 = plStack_c0 + 1;
          lVar5 = *plVar13;
          *(int *)plVar13 = (int)*plVar13 + -1;
          UNLOCK();
          if ((int)lVar5 == 1) {
            (**(code **)*plStack_c0)(plStack_c0);
            LOCK();
            piVar2 = (int *)((longlong)plVar11 + 0xc);
            iVar3 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar3 == 1) {
              (**(code **)(*plVar11 + 8))(plVar11);
            }
          }
        }
        plVar11 = plStack_70;
        uVar4 = *(undefined8 *)(lVar6 + 0x180);
        if (plStack_70 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_70 + 1) = (int)plStack_70[1] + 1;
          UNLOCK();
        }
        local_c8 = local_78;
        plStack_c0 = plStack_70;
        local_a0 = (undefined8 *)0x0;
        plStack_98 = (longlong *)0x0;
        local_90 = 0;
        FUN_1400adcc0(&local_a0,1);
        *local_a0 = 0;
        local_a0[1] = 0;
        if (plStack_c0 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_c0 + 1) = (int)plStack_c0[1] + 1;
          UNLOCK();
        }
        *local_a0 = local_c8;
        local_a0[1] = plStack_c0;
        plStack_98 = local_a0 + 2;
        FUN_140048f50(uVar4,&local_a0);
        FUN_1400201d0(&local_a0);
        _eh_vector_destructor_iterator_(&local_c8,0x10,1,FUN_1400048c0);
        if (plVar9 != (longlong *)0x0) {
          LOCK();
          plVar13 = plVar9 + 1;
          lVar5 = *plVar13;
          *(int *)plVar13 = (int)*plVar13 + -1;
          UNLOCK();
          if ((int)lVar5 == 1) {
            (**(code **)*plVar9)(plVar9);
            LOCK();
            piVar2 = (int *)((longlong)plVar9 + 0xc);
            iVar3 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar3 == 1) {
              (**(code **)(*plVar9 + 8))(plVar9);
            }
          }
        }
        plVar9 = local_78;
      }
    }
    param_2 = local_b0;
    *local_b0 = plVar9;
    local_b0[1] = plVar11;
    if (plVar12 != (longlong *)0x0) {
      LOCK();
      plVar11 = plVar12 + 1;
      lVar5 = *plVar11;
      *(int *)plVar11 = (int)*plVar11 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar12)(plVar12);
        LOCK();
        piVar2 = (int *)((longlong)plVar12 + 0xc);
        iVar3 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar12 + 8))(plVar12);
        }
      }
    }
  }
  return param_2;
}


=== FUN_1400df670 1400df670

void FUN_1400df670(undefined8 *param_1,longlong param_2)

{
  int *piVar1;
  longlong lVar2;
  undefined8 *puVar3;
  
  lVar2 = *(longlong *)(param_2 + 0xf8);
  puVar3 = *(undefined8 **)(lVar2 + 0xf8);
  if (puVar3 == *(undefined8 **)(lVar2 + 0x100)) {
    FUN_1400209b0();
    return;
  }
  *puVar3 = 0;
  puVar3[1] = 0;
  if (param_1[1] != 0) {
    LOCK();
    piVar1 = (int *)(param_1[1] + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  *puVar3 = *param_1;
  puVar3[1] = param_1[1];
  *(longlong *)(lVar2 + 0xf8) = *(longlong *)(lVar2 + 0xf8) + 0x10;
  return;
}


=== FUN_14003d690 14003d690

void FUN_14003d690(undefined8 *param_1)

{
  *param_1 = CDialogInsertScriptSlide::vftable;
  if (param_1[0xe1] != 0) {
    lua_close();
    param_1[0xe1] = 0;
  }
  FUN_14003e440(param_1 + 0xed);
  FUN_14002b460(param_1 + 0xea);
  FUN_140002a40(param_1 + 0xe6);
  FUN_140002a40(param_1 + 0xe2);
  param_1[0xc3] = CDarkComboBox::vftable;
  FUN_140128d84();
  FUN_140128e24(param_1 + 0xa6);
  param_1[0x85] = CMargreteScriptControlPanelWnd::vftable;
  FUN_140095150(param_1 + 0xa3);
  FUN_1400f33c0(param_1 + 0x85);
  FUN_140128e24(param_1 + 0x68);
  param_1[0x35] = CSlidePreviewWnd::vftable;
  FUN_1400b8200(param_1 + 0x56);
  FUN_14003e440(param_1 + 0x53);
  FUN_1400f33c0(param_1 + 0x35);
  FUN_140004cf0(param_1);
  return;
}


