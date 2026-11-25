=== FUN_14003a980 14003a980

undefined8 * FUN_14003a980(undefined8 *param_1,undefined8 param_2)

{
  FUN_140102524(param_1,0x13c,param_2);
  *(undefined1 *)(param_1 + 0x2e) = 1;
  param_1[0x2f] = 0;
  param_1[0x30] = 0;
  param_1[0x31] = 0;
  *(undefined1 *)(param_1 + 0x32) = 1;
  param_1[0x33] = 0;
  param_1[0x34] = 0;
  *param_1 = CDialogInsertBPMEvent::vftable;
  *(undefined4 *)(param_1 + 0x35) = 0x42f00000;
  CWnd::CWnd((CWnd *)(param_1 + 0x36));
  *(undefined ***)(param_1 + 0x36) = CDarkEdit::vftable;
  CWnd::CWnd((CWnd *)(param_1 + 0x53));
  *(undefined ***)(param_1 + 0x53) = CDarkSpinButtonCtrl::vftable;
  *(undefined4 *)(param_1 + 0x70) = 0;
  return param_1;
}


=== FUN_14003eea0 14003eea0

undefined8 * FUN_14003eea0(undefined8 *param_1,undefined8 param_2)

{
  FUN_140102524(param_1,0x13e,param_2);
  *(undefined1 *)(param_1 + 0x2e) = 1;
  param_1[0x2f] = 0;
  param_1[0x30] = 0;
  param_1[0x31] = 0;
  *(undefined1 *)(param_1 + 0x32) = 1;
  param_1[0x33] = 0;
  param_1[0x34] = 0;
  *param_1 = CDialogInsertTimelineSpeedEvent::vftable;
  *(undefined4 *)(param_1 + 0x35) = 0x42f00000;
  CWnd::CWnd((CWnd *)(param_1 + 0x36));
  *(undefined ***)(param_1 + 0x36) = CDarkEdit::vftable;
  CWnd::CWnd((CWnd *)(param_1 + 0x53));
  *(undefined ***)(param_1 + 0x53) = CDarkSpinButtonCtrl::vftable;
  *(undefined4 *)(param_1 + 0x70) = 0;
  return param_1;
}


=== FUN_140039d40 140039d40

undefined8 * FUN_140039d40(undefined8 *param_1,undefined8 param_2)

{
  FUN_140102524(param_1,0x13d,param_2);
  *(undefined1 *)(param_1 + 0x2e) = 1;
  param_1[0x2f] = 0;
  param_1[0x30] = 0;
  param_1[0x31] = 0;
  *(undefined1 *)(param_1 + 0x32) = 1;
  param_1[0x33] = 0;
  param_1[0x34] = 0;
  *param_1 = CDialogInsertBeatEvent::vftable;
  *(undefined4 *)(param_1 + 0x35) = 4;
  *(undefined4 *)((longlong)param_1 + 0x1ac) = 4;
  CWnd::CWnd((CWnd *)(param_1 + 0x36));
  *(undefined ***)(param_1 + 0x36) = CDarkComboBox::vftable;
  *(undefined1 *)(param_1 + 0x53) = 0;
  CWnd::CWnd((CWnd *)(param_1 + 0x54));
  *(undefined ***)(param_1 + 0x54) = CDarkComboBox::vftable;
  *(undefined1 *)(param_1 + 0x71) = 0;
  return param_1;
}


=== FUN_14003ce40 14003ce40

undefined8 * FUN_14003ce40(undefined8 *param_1,undefined8 param_2)

{
  FUN_140102524(param_1,0x203,param_2);
  *(undefined1 *)(param_1 + 0x2e) = 1;
  param_1[0x2f] = 0;
  param_1[0x30] = 0;
  param_1[0x31] = 0;
  *(undefined1 *)(param_1 + 0x32) = 1;
  param_1[0x33] = 0;
  param_1[0x34] = 0;
  *param_1 = CDialogInsertNoteSpeedEvent::vftable;
  *(undefined4 *)(param_1 + 0x35) = 0x42f00000;
  CWnd::CWnd((CWnd *)(param_1 + 0x36));
  *(undefined ***)(param_1 + 0x36) = CDarkEdit::vftable;
  CWnd::CWnd((CWnd *)(param_1 + 0x53));
  *(undefined ***)(param_1 + 0x53) = CDarkSpinButtonCtrl::vftable;
  *(undefined4 *)(param_1 + 0x70) = 0;
  return param_1;
}


=== FUN_1400c80f0 1400c80f0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

ulonglong FUN_1400c80f0(longlong *param_1,int param_2,int param_3,int param_4)

{
  uint *puVar1;
  int *piVar2;
  uint uVar3;
  longlong lVar4;
  undefined8 *puVar5;
  int iVar6;
  longlong *plVar7;
  longlong *plVar8;
  int iVar9;
  longlong *plVar10;
  longlong *plVar11;
  longlong *plVar12;
  longlong *plVar13;
  double dVar14;
  double dVar15;
  undefined1 auStack_e8 [32];
  int local_c8;
  int local_c4;
  int local_c0;
  longlong *local_b8;
  longlong *local_b0;
  longlong *local_a8;
  longlong *plStack_a0;
  longlong *local_98;
  longlong *plStack_90;
  longlong *local_88;
  longlong *plStack_80;
  longlong *local_78;
  longlong *plStack_70;
  longlong *local_68;
  longlong *plStack_60;
  ulonglong local_58;
  
  local_58 = DAT_1403f19c0 ^ (ulonglong)auStack_e8;
  iVar9 = 0;
  local_c8 = param_3;
  local_c4 = param_4;
  local_c0 = param_2;
  local_a8 = param_1;
  local_b8 = (longlong *)FUN_1400f3188(0x40);
  if (local_b8 == (longlong *)0x0) {
    local_b8 = (longlong *)0x0;
  }
  else {
    *local_b8 = 0;
    local_b8[1] = 0;
    *(undefined4 *)(local_b8 + 1) = 1;
    *(undefined4 *)((longlong)local_b8 + 0xc) = 1;
    *local_b8 = (longlong)std::_Ref_count_obj2<ChuniChartEventBeatChange>::vftable;
    local_b8[2] = 0;
    local_b8[3] = 0;
    local_b8[4] = 0;
    local_b8[5] = 0;
    local_b8[6] = 0;
    local_b8[7] = 0;
    *(undefined4 *)(local_b8 + 3) = 0;
    local_b8[4] = 0;
    local_b8[5] = 0;
    local_b8[2] = (longlong)ChuniChartEventBeatChange::vftable;
    local_b8[6] = 0;
    *(undefined4 *)(local_b8 + 7) = 1;
  }
  plVar13 = local_b8;
  plVar7 = local_b8 + 2;
  *(int *)(local_b8 + 6) = param_2;
  *(int *)((longlong)local_b8 + 0x34) = param_3;
  *(int *)(local_b8 + 7) = param_4;
  dVar15 = 0.0;
  plVar10 = *(longlong **)(param_1[0x30] + 0x370);
  plVar11 = *(longlong **)(param_1[0x30] + 0x378);
  plVar8 = plVar10;
  dVar14 = 0.0;
  if (plVar10 == plVar11) {
    iVar9 = 0;
  }
  else {
    do {
      dVar15 = dVar14;
      lVar4 = *plVar8;
      if (param_2 < *(int *)(lVar4 + 0x20)) {
        iVar9 = *(int *)(lVar4 + 0x20) - param_2;
        break;
      }
      dVar15 = (double)*(int *)(lVar4 + 0x24) / (double)*(int *)(lVar4 + 0x28);
      plVar8 = plVar8 + 2;
      dVar14 = dVar15;
    } while (plVar8 != plVar11);
    do {
      if (param_2 == *(int *)(*plVar10 + 0x20)) {
        if (plVar10[1] != 0) {
          LOCK();
          piVar2 = (int *)(plVar10[1] + 8);
          *piVar2 = *piVar2 + 1;
          UNLOCK();
        }
        local_68 = (longlong *)*plVar10;
        plStack_60 = (longlong *)plVar10[1];
        goto LAB_1400c8275;
      }
      plVar10 = plVar10 + 2;
    } while (plVar10 != plVar11);
  }
  local_68 = (longlong *)0x0;
  plStack_60 = (longlong *)0x0;
LAB_1400c8275:
  plVar11 = plStack_60;
  plVar10 = local_68;
  local_b0 = plStack_60;
  local_78 = plVar7;
  plStack_70 = local_b8;
  if (local_68 == (longlong *)0x0) {
    lVar4 = param_1[0x30];
    piVar2 = (int *)(lVar4 + 0x418);
    *piVar2 = *piVar2 + 1;
    *(undefined4 *)(local_b8 + 3) = *(undefined4 *)(lVar4 + 0x418);
    FUN_140048540(param_1[0x30],&local_78);
    local_a8 = (longlong *)FUN_1400f3188(0x30);
    if (local_a8 == (longlong *)0x0) {
      plVar10 = (longlong *)0x0;
    }
    else {
      *local_a8 = 0;
      local_a8[1] = 0;
      *(undefined4 *)(local_a8 + 1) = 1;
      *(undefined4 *)((longlong)local_a8 + 0xc) = 1;
      *local_a8 = (longlong)
                  std::_Ref_count_obj2<UndoActionEventInsert<ChuniChartEventBeatChange>_>::vftable;
      local_a8[2] = 0;
      local_a8[3] = 0;
      local_a8[4] = 0;
      local_a8[5] = 0;
      *(undefined1 *)(local_a8 + 3) = 0;
      local_a8[2] = (longlong)UndoActionEventInsert<ChuniChartEventBeatChange>::vftable;
      local_a8[4] = 0;
      local_a8[5] = 0;
      plVar10 = local_a8;
    }
    plVar13 = plVar10 + 2;
    local_88 = plVar13;
    plStack_80 = plVar10;
    FUN_140007970(plVar10 + 4,&local_78);
    local_98 = param_1 + 0x32;
    plVar7 = (longlong *)*local_98;
    if (plVar10 != (longlong *)0x0) {
      LOCK();
      *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
      UNLOCK();
    }
    local_a8 = plVar13;
    plStack_a0 = plVar10;
    if (((plVar13 != (longlong *)0x0) && (0 < (int)plVar7[2])) && ((char)plVar10[3] == '\0')) {
      *(undefined1 *)(plVar10 + 3) = 1;
      puVar5 = (undefined8 *)plVar7[6];
      if (puVar5 == (undefined8 *)plVar7[7]) {
        plVar7 = (longlong *)FUN_140020c00(plVar7 + 5,puVar5,&local_a8);
      }
      else {
        *puVar5 = 0;
        puVar5[1] = 0;
        if (plVar10 != (longlong *)0x0) {
          LOCK();
          *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
          UNLOCK();
        }
        *puVar5 = plVar13;
        puVar5[1] = plVar10;
        plVar7[6] = plVar7[6] + 0x10;
      }
    }
    plVar13 = plStack_a0;
    if (plStack_a0 != (longlong *)0x0) {
      LOCK();
      puVar1 = (uint *)(plStack_a0 + 1);
      uVar3 = *puVar1;
      plVar7 = (longlong *)(ulonglong)uVar3;
      *puVar1 = *puVar1 - 1;
      UNLOCK();
      if (uVar3 == 1) {
        (**(code **)*plStack_a0)(plStack_a0);
        LOCK();
        puVar1 = (uint *)((longlong)plVar13 + 0xc);
        uVar3 = *puVar1;
        plVar7 = (longlong *)(ulonglong)uVar3;
        *puVar1 = *puVar1 - 1;
        UNLOCK();
        if (uVar3 == 1) {
          plVar7 = (longlong *)(**(code **)(*plVar13 + 8))(plVar13);
        }
      }
    }
    if (plVar10 != (longlong *)0x0) {
      LOCK();
      puVar1 = (uint *)(plVar10 + 1);
      uVar3 = *puVar1;
      plVar7 = (longlong *)(ulonglong)uVar3;
      *puVar1 = *puVar1 - 1;
      UNLOCK();
      if (uVar3 == 1) {
        (**(code **)*plVar10)(plVar10);
        LOCK();
        puVar1 = (uint *)((longlong)plVar10 + 0xc);
        uVar3 = *puVar1;
        plVar7 = (longlong *)(ulonglong)uVar3;
        *puVar1 = *puVar1 - 1;
        UNLOCK();
        if (uVar3 == 1) {
          plVar7 = (longlong *)(**(code **)(*plVar10 + 8))(plVar10);
        }
      }
    }
    local_b8 = plStack_70;
    plVar13 = plStack_70;
  }
  else {
    local_98 = (longlong *)0x0;
    plStack_90 = (longlong *)0x0;
    FUN_1400d3ab0(&local_98);
    plVar8 = local_98;
    if ((char)local_98[4] == '\0') {
      FUN_140007970(local_98 + 2,&local_68);
      (**(code **)(*plVar10 + 0x10))(plVar10,plVar8 + 5);
      *(undefined1 *)(plVar8 + 4) = 1;
    }
    *(int *)(plVar13 + 3) = (int)plVar10[1];
    (**(code **)(*plVar10 + 8))(plVar10,plVar7);
    (**(code **)(*plVar10 + 0x10))(plVar10,plVar8 + 0xb);
    plVar10 = plStack_90;
    plVar12 = param_1 + 0x32;
    plVar7 = (longlong *)*plVar12;
    if (plStack_90 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_90 + 1) = (int)plStack_90[1] + 1;
      UNLOCK();
    }
    local_88 = local_98;
    plStack_80 = plStack_90;
    if ((0 < (int)plVar7[2]) && ((char)plVar8[1] == '\0')) {
      *(undefined1 *)(plVar8 + 1) = 1;
      puVar5 = (undefined8 *)plVar7[6];
      if (puVar5 == (undefined8 *)plVar7[7]) {
        plVar7 = (longlong *)FUN_140020c00(plVar7 + 5,puVar5,&local_88);
      }
      else {
        *puVar5 = 0;
        puVar5[1] = 0;
        if (plStack_90 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_90 + 1) = (int)plStack_90[1] + 1;
          UNLOCK();
        }
        *puVar5 = plVar8;
        puVar5[1] = plStack_90;
        plVar7[6] = plVar7[6] + 0x10;
      }
    }
    plVar8 = plStack_80;
    if (plStack_80 != (longlong *)0x0) {
      LOCK();
      puVar1 = (uint *)(plStack_80 + 1);
      uVar3 = *puVar1;
      plVar7 = (longlong *)(ulonglong)uVar3;
      *puVar1 = *puVar1 - 1;
      UNLOCK();
      if (uVar3 == 1) {
        (**(code **)*plStack_80)(plStack_80);
        LOCK();
        puVar1 = (uint *)((longlong)plVar8 + 0xc);
        uVar3 = *puVar1;
        plVar7 = (longlong *)(ulonglong)uVar3;
        *puVar1 = *puVar1 - 1;
        UNLOCK();
        if (uVar3 == 1) {
          plVar7 = (longlong *)(**(code **)(*plVar8 + 8))(plVar8);
        }
      }
    }
    if (plVar10 != (longlong *)0x0) {
      LOCK();
      puVar1 = (uint *)(plVar10 + 1);
      uVar3 = *puVar1;
      plVar7 = (longlong *)(ulonglong)uVar3;
      *puVar1 = *puVar1 - 1;
      UNLOCK();
      if (uVar3 == 1) {
        local_98 = plVar12;
        (**(code **)*plVar10)(plVar10);
        LOCK();
        puVar1 = (uint *)((longlong)plVar10 + 0xc);
        uVar3 = *puVar1;
        plVar7 = (longlong *)(ulonglong)uVar3;
        *puVar1 = *puVar1 - 1;
        UNLOCK();
        if (uVar3 == 1) {
          local_98 = plVar12;
          plVar7 = (longlong *)(**(code **)(*plVar10 + 8))(plVar10);
        }
      }
    }
    param_1 = local_a8;
    local_98 = plVar12;
  }
  if (0 < iVar9) {
    dVar14 = ceil((double)iVar9 / (((double)local_c8 / (double)local_c4) / dVar15));
    plVar12 = local_98;
    iVar6 = local_c0;
    iVar9 = (int)(dVar14 - (double)iVar9);
    plVar10 = *(longlong **)(param_1[0x30] + 0x370);
    plVar8 = *(longlong **)(param_1[0x30] + 0x378);
    plVar7 = plVar8;
    local_c8 = iVar9;
    if (plVar10 != plVar8) {
      do {
        plVar7 = (longlong *)*plVar10;
        if (iVar6 < *(int *)(plVar7 + 4)) {
          local_a8 = (longlong *)0x0;
          plStack_a0 = (longlong *)0x0;
          FUN_1400d3ab0(&local_a8);
          plVar11 = local_a8;
          if ((char)local_a8[4] == '\0') {
            FUN_140007970(local_a8 + 2,plVar10);
            (**(code **)(*(longlong *)*plVar10 + 0x10))((longlong *)*plVar10,plVar11 + 5);
            *(undefined1 *)(plVar11 + 4) = 1;
          }
          *(int *)(*plVar10 + 0x20) = *(int *)(*plVar10 + 0x20) + iVar9;
          (**(code **)(*(longlong *)*plVar10 + 0x10))((longlong *)*plVar10,plVar11 + 0xb);
          plVar13 = plStack_a0;
          plVar7 = (longlong *)*plVar12;
          if (plStack_a0 != (longlong *)0x0) {
            LOCK();
            *(int *)(plStack_a0 + 1) = (int)plStack_a0[1] + 1;
            UNLOCK();
          }
          local_88 = local_a8;
          plStack_80 = plStack_a0;
          if ((0 < (int)plVar7[2]) && ((char)plVar11[1] == '\0')) {
            *(undefined1 *)(plVar11 + 1) = 1;
            puVar5 = (undefined8 *)plVar7[6];
            if (puVar5 == (undefined8 *)plVar7[7]) {
              plVar7 = (longlong *)FUN_140020c00(plVar7 + 5,puVar5,&local_88);
            }
            else {
              *puVar5 = 0;
              puVar5[1] = 0;
              if (plStack_a0 != (longlong *)0x0) {
                LOCK();
                *(int *)(plStack_a0 + 1) = (int)plStack_a0[1] + 1;
                UNLOCK();
              }
              *puVar5 = plVar11;
              puVar5[1] = plStack_a0;
              plVar7[6] = plVar7[6] + 0x10;
            }
          }
          plVar11 = plStack_80;
          if (plStack_80 != (longlong *)0x0) {
            LOCK();
            puVar1 = (uint *)(plStack_80 + 1);
            uVar3 = *puVar1;
            plVar7 = (longlong *)(ulonglong)uVar3;
            *puVar1 = *puVar1 - 1;
            UNLOCK();
            if (uVar3 == 1) {
              (**(code **)*plStack_80)(plStack_80);
              LOCK();
              puVar1 = (uint *)((longlong)plVar11 + 0xc);
              uVar3 = *puVar1;
              plVar7 = (longlong *)(ulonglong)uVar3;
              *puVar1 = *puVar1 - 1;
              UNLOCK();
              if (uVar3 == 1) {
                plVar7 = (longlong *)(**(code **)(*plVar11 + 8))(plVar11);
              }
            }
          }
          if (plVar13 != (longlong *)0x0) {
            LOCK();
            puVar1 = (uint *)(plVar13 + 1);
            uVar3 = *puVar1;
            plVar7 = (longlong *)(ulonglong)uVar3;
            *puVar1 = *puVar1 - 1;
            UNLOCK();
            if (uVar3 == 1) {
              (**(code **)*plVar13)(plVar13);
              LOCK();
              puVar1 = (uint *)((longlong)plVar13 + 0xc);
              uVar3 = *puVar1;
              plVar7 = (longlong *)(ulonglong)uVar3;
              *puVar1 = *puVar1 - 1;
              UNLOCK();
              if (uVar3 == 1) {
                plVar7 = (longlong *)(**(code **)(*plVar13 + 8))(plVar13);
              }
            }
          }
          iVar9 = local_c8;
        }
        plVar10 = plVar10 + 2;
      } while (plVar10 != plVar8);
      plVar11 = local_b0;
      plVar13 = local_b8;
    }
  }
  if (plVar11 != (longlong *)0x0) {
    LOCK();
    puVar1 = (uint *)(plVar11 + 1);
    uVar3 = *puVar1;
    plVar7 = (longlong *)(ulonglong)uVar3;
    *puVar1 = *puVar1 - 1;
    UNLOCK();
    if (uVar3 == 1) {
      (**(code **)*plVar11)(plVar11);
      LOCK();
      puVar1 = (uint *)((longlong)plVar11 + 0xc);
      uVar3 = *puVar1;
      plVar7 = (longlong *)(ulonglong)uVar3;
      *puVar1 = *puVar1 - 1;
      UNLOCK();
      if (uVar3 == 1) {
        plVar7 = (longlong *)(**(code **)(*plVar11 + 8))(plVar11);
      }
    }
  }
  if (plVar13 != (longlong *)0x0) {
    LOCK();
    puVar1 = (uint *)(plVar13 + 1);
    uVar3 = *puVar1;
    plVar7 = (longlong *)(ulonglong)uVar3;
    *puVar1 = *puVar1 - 1;
    UNLOCK();
    if (uVar3 == 1) {
      plVar7 = (longlong *)(**(code **)*plVar13)(plVar13);
      LOCK();
      piVar2 = (int *)((longlong)plVar13 + 0xc);
      iVar9 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar9 == 1) {
        plVar7 = (longlong *)(**(code **)(*plVar13 + 8))(plVar13);
      }
    }
  }
  return (ulonglong)plVar7 & 0xffffffffffffff00;
}


=== FUN_140048d30 140048d30

int FUN_140048d30(longlong param_1,int param_2)

{
  longlong lVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  longlong *plVar5;
  double dVar6;
  
  iVar2 = 0;
  iVar3 = 0;
  dVar6 = DAT_140398678;
  for (plVar5 = *(longlong **)(param_1 + 0x370); plVar5 != *(longlong **)(param_1 + 0x378);
      plVar5 = plVar5 + 2) {
    lVar1 = *plVar5;
    iVar4 = (int)((double)(*(int *)(lVar1 + 0x20) - iVar3) * dVar6 * DAT_140398750 + (double)iVar2);
    if (param_2 <= iVar4) break;
    dVar6 = (double)*(int *)(lVar1 + 0x24) / (double)*(int *)(lVar1 + 0x28);
    iVar2 = iVar4;
    iVar3 = *(int *)(lVar1 + 0x20);
  }
  return (int)((double)(param_2 - iVar2) / (dVar6 * DAT_140398750) + (double)iVar3);
}


=== FUN_1400c9f00 1400c9f00

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400c9f00(longlong param_1,int param_2)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong *plVar4;
  undefined8 *puVar5;
  longlong lVar6;
  longlong *plVar7;
  longlong *plVar8;
  undefined1 auStack_88 [32];
  longlong *local_68;
  longlong *local_60;
  longlong *local_58;
  longlong *plStack_50;
  longlong *local_48;
  longlong *plStack_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_88;
  plVar8 = *(longlong **)(*(longlong *)(param_1 + 0x180) + 0x3a0);
  do {
    if (plVar8 == *(longlong **)(*(longlong *)(param_1 + 0x180) + 0x3a8)) {
      local_58 = (longlong *)0x0;
      plStack_50 = (longlong *)0x0;
LAB_1400c9f6e:
      if (local_58 == (longlong *)0x0) {
        local_68 = (longlong *)FUN_1400f3188(0x38);
        plVar8 = plStack_50;
        if (local_68 == (longlong *)0x0) {
          plVar7 = (longlong *)0x0;
        }
        else {
          *local_68 = 0;
          local_68[1] = 0;
          *(undefined4 *)(local_68 + 1) = 1;
          *(undefined4 *)((longlong)local_68 + 0xc) = 1;
          *local_68 = (longlong)std::_Ref_count_obj2<ChuniChartEventMeasBreaker>::vftable;
          local_68[2] = 0;
          local_68[3] = 0;
          local_68[4] = 0;
          local_68[5] = 0;
          local_68[6] = 0;
          *(undefined4 *)(local_68 + 3) = 0;
          local_68[4] = 0;
          local_68[5] = 0;
          local_68[2] = (longlong)ChuniChartEventMeasBreaker::vftable;
          *(undefined4 *)(local_68 + 6) = 0;
          plVar7 = local_68;
        }
        local_58 = plVar7 + 2;
        if (plStack_50 != (longlong *)0x0) {
          LOCK();
          plVar4 = plStack_50 + 1;
          lVar6 = *plVar4;
          *(int *)plVar4 = (int)*plVar4 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            puVar5 = (undefined8 *)*plStack_50;
            plStack_50 = plVar7;
            (*(code *)*puVar5)(plVar8);
            LOCK();
            piVar2 = (int *)((longlong)plVar8 + 0xc);
            iVar3 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            plVar7 = plStack_50;
            if (iVar3 == 1) {
              (**(code **)(*plVar8 + 8))(plVar8);
              plVar7 = plStack_50;
            }
          }
        }
        plStack_50 = plVar7;
        lVar6 = *(longlong *)(param_1 + 0x180);
        piVar2 = (int *)(lVar6 + 0x418);
        *piVar2 = *piVar2 + 1;
        *(undefined4 *)(local_58 + 1) = *(undefined4 *)(lVar6 + 0x418);
        *(int *)(local_58 + 4) = param_2;
        FUN_140048760(*(undefined8 *)(param_1 + 0x180),&local_58);
        local_68 = (longlong *)FUN_1400f3188(0x30);
        if (local_68 == (longlong *)0x0) {
          plVar8 = (longlong *)0x0;
        }
        else {
          *local_68 = 0;
          local_68[1] = 0;
          *(undefined4 *)(local_68 + 1) = 1;
          *(undefined4 *)((longlong)local_68 + 0xc) = 1;
          *local_68 = (longlong)
                      std::_Ref_count_obj2<UndoActionEventInsert<ChuniChartEventMeasBreaker>_>::
                      vftable;
          local_68[2] = 0;
          local_68[3] = 0;
          local_68[4] = 0;
          local_68[5] = 0;
          *(undefined1 *)(local_68 + 3) = 0;
          local_68[2] = (longlong)UndoActionEventInsert<ChuniChartEventMeasBreaker>::vftable;
          local_68[4] = 0;
          local_68[5] = 0;
          plVar8 = local_68;
        }
        plVar7 = plVar8 + 2;
        if (plStack_50 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_50 + 1) = (int)plStack_50[1] + 1;
          UNLOCK();
        }
        plVar8[4] = (longlong)local_58;
        plVar4 = (longlong *)plVar8[5];
        plVar8[5] = (longlong)plStack_50;
        local_48 = plVar7;
        plStack_40 = plVar8;
        if (plVar4 != (longlong *)0x0) {
          LOCK();
          plVar1 = plVar4 + 1;
          lVar6 = *plVar1;
          *(int *)plVar1 = (int)*plVar1 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plVar4)(plVar4);
            LOCK();
            piVar2 = (int *)((longlong)plVar4 + 0xc);
            iVar3 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar3 == 1) {
              (**(code **)(*plVar4 + 8))(plVar4);
            }
          }
        }
        lVar6 = *(longlong *)(param_1 + 400);
        if (plVar8 != (longlong *)0x0) {
          LOCK();
          *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
          UNLOCK();
        }
        local_68 = plVar7;
        local_60 = plVar8;
        if (((plVar7 != (longlong *)0x0) && (0 < *(int *)(lVar6 + 0x10))) &&
           ((char)plVar8[3] == '\0')) {
          *(undefined1 *)(plVar8 + 3) = 1;
          puVar5 = *(undefined8 **)(lVar6 + 0x30);
          if (puVar5 == *(undefined8 **)(lVar6 + 0x38)) {
            FUN_140020c00(lVar6 + 0x28,puVar5,&local_68);
          }
          else {
            *puVar5 = 0;
            puVar5[1] = 0;
            if (plVar8 != (longlong *)0x0) {
              LOCK();
              *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
              UNLOCK();
            }
            *puVar5 = plVar7;
            puVar5[1] = plVar8;
            *(longlong *)(lVar6 + 0x30) = *(longlong *)(lVar6 + 0x30) + 0x10;
          }
        }
        plVar7 = local_60;
        if (local_60 != (longlong *)0x0) {
          LOCK();
          plVar4 = local_60 + 1;
          lVar6 = *plVar4;
          *(int *)plVar4 = (int)*plVar4 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*local_60)(local_60);
            LOCK();
            piVar2 = (int *)((longlong)plVar7 + 0xc);
            iVar3 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar3 == 1) {
              (**(code **)(*plVar7 + 8))(plVar7);
            }
          }
        }
      }
      else {
        local_68 = (longlong *)FUN_1400f3188(0x30);
        if (local_68 == (longlong *)0x0) {
          plVar8 = (longlong *)0x0;
        }
        else {
          *local_68 = 0;
          local_68[1] = 0;
          *(undefined4 *)(local_68 + 1) = 1;
          *(undefined4 *)((longlong)local_68 + 0xc) = 1;
          *local_68 = (longlong)
                      std::_Ref_count_obj2<UndoActionEventDelete<ChuniChartEventMeasBreaker>_>::
                      vftable;
          local_68[2] = 0;
          local_68[3] = 0;
          local_68[4] = 0;
          local_68[5] = 0;
          *(undefined1 *)(local_68 + 3) = 0;
          local_68[4] = 0;
          local_68[5] = 0;
          local_68[2] = (longlong)UndoActionEventDelete<ChuniChartEventMeasBreaker>::vftable;
          plVar8 = local_68;
        }
        plVar7 = plVar8 + 2;
        if (plStack_50 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_50 + 1) = (int)plStack_50[1] + 1;
          UNLOCK();
        }
        plVar8[4] = (longlong)local_58;
        plVar4 = (longlong *)plVar8[5];
        plVar8[5] = (longlong)plStack_50;
        local_48 = plVar7;
        plStack_40 = plVar8;
        if (plVar4 != (longlong *)0x0) {
          LOCK();
          plVar1 = plVar4 + 1;
          lVar6 = *plVar1;
          *(int *)plVar1 = (int)*plVar1 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plVar4)(plVar4);
            LOCK();
            piVar2 = (int *)((longlong)plVar4 + 0xc);
            iVar3 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar3 == 1) {
              (**(code **)(*plVar4 + 8))(plVar4);
            }
          }
        }
        lVar6 = *(longlong *)(param_1 + 400);
        if (plVar8 != (longlong *)0x0) {
          LOCK();
          *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
          UNLOCK();
        }
        local_68 = plVar7;
        local_60 = plVar8;
        if (((plVar7 != (longlong *)0x0) && (0 < *(int *)(lVar6 + 0x10))) &&
           ((char)plVar8[3] == '\0')) {
          *(undefined1 *)(plVar8 + 3) = 1;
          puVar5 = *(undefined8 **)(lVar6 + 0x30);
          if (puVar5 == *(undefined8 **)(lVar6 + 0x38)) {
            FUN_140020c00(lVar6 + 0x28,puVar5,&local_68);
          }
          else {
            *puVar5 = 0;
            puVar5[1] = 0;
            if (plVar8 != (longlong *)0x0) {
              LOCK();
              *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
              UNLOCK();
            }
            *puVar5 = plVar7;
            puVar5[1] = plVar8;
            *(longlong *)(lVar6 + 0x30) = *(longlong *)(lVar6 + 0x30) + 0x10;
          }
        }
        plVar7 = local_60;
        if (local_60 != (longlong *)0x0) {
          LOCK();
          plVar4 = local_60 + 1;
          lVar6 = *plVar4;
          *(int *)plVar4 = (int)*plVar4 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*local_60)(local_60);
            LOCK();
            piVar2 = (int *)((longlong)plVar7 + 0xc);
            iVar3 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar3 == 1) {
              (**(code **)(*plVar7 + 8))(plVar7);
            }
          }
        }
        FUN_140048880(*(undefined8 *)(param_1 + 0x180),&local_58);
      }
      if (plVar8 != (longlong *)0x0) {
        LOCK();
        plVar7 = plVar8 + 1;
        lVar6 = *plVar7;
        *(int *)plVar7 = (int)*plVar7 + -1;
        UNLOCK();
        if ((int)lVar6 == 1) {
          (**(code **)*plVar8)(plVar8);
          LOCK();
          piVar2 = (int *)((longlong)plVar8 + 0xc);
          iVar3 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar3 == 1) {
            (**(code **)(*plVar8 + 8))(plVar8);
          }
        }
      }
      plVar8 = plStack_50;
      if (plStack_50 != (longlong *)0x0) {
        LOCK();
        plVar7 = plStack_50 + 1;
        lVar6 = *plVar7;
        *(int *)plVar7 = (int)*plVar7 + -1;
        UNLOCK();
        if ((int)lVar6 == 1) {
          (**(code **)*plStack_50)(plStack_50);
          LOCK();
          piVar2 = (int *)((longlong)plVar8 + 0xc);
          iVar3 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar3 == 1) {
            (**(code **)(*plVar8 + 8))(plVar8);
          }
        }
      }
      return;
    }
    if (param_2 == *(int *)(*plVar8 + 0x20)) {
      if (plVar8[1] != 0) {
        LOCK();
        piVar2 = (int *)(plVar8[1] + 8);
        *piVar2 = *piVar2 + 1;
        UNLOCK();
      }
      local_58 = (longlong *)*plVar8;
      plStack_50 = (longlong *)plVar8[1];
      goto LAB_1400c9f6e;
    }
    plVar8 = plVar8 + 2;
  } while( true );
}


