=== FUN_1400e7d80 1400e7d80

undefined8 * FUN_1400e7d80(undefined8 *param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  undefined8 *puVar6;
  
  FUN_14016f464();
  *param_1 = CMainFrame::vftable;
  FUN_14017123c(param_1 + 0xde);
  FUN_14010732c(param_1 + 0x356);
  FUN_14010732c(param_1 + 0x5c0);
  FUN_14010732c(param_1 + 0x82a);
  FUN_14010732c(param_1 + 0xa94);
  CMFCStatusBar::CMFCStatusBar((CMFCStatusBar *)(param_1 + 0xcfe));
  CSplitterWndEx::CSplitterWndEx((CSplitterWndEx *)(param_1 + 0xd82));
  FUN_140147d3c(param_1 + 0xdb2);
  param_1[0xdb2] = CPaneProofread::vftable;
  param_1[0xe4e] = 0;
  CWnd::CWnd((CWnd *)(param_1 + 0xe4f));
  param_1[0xe4f] = CDarkListCtrl::vftable;
  CWnd::CWnd((CWnd *)(param_1 + 0xe6c));
  param_1[0xe6c] = CDarkHeaderCtrl::vftable;
  param_1[0xe89] = 0xffffffffffffffff;
  FUN_140147d3c(param_1 + 0xe8a);
  param_1[0xe8a] = CPaneFrontView::vftable;
  CWnd::CWnd((CWnd *)(param_1 + 0xf26));
  *(undefined ***)(param_1 + 0xf26) = CPaneFrontViewRenderTarget::vftable;
  param_1[0xf43] = 0;
  param_1[0xf44] = 0;
  param_1[0xf45] = 0;
  FUN_1400af720(param_1 + 0xf46);
  param_1[0xf46] = CChartRendererFrontView::vftable;
  param_1[4000] = 0;
  *(undefined4 *)(param_1 + 0xfa1) = 0x3f800000;
  *(undefined8 *)((longlong)param_1 + 0x7d0c) = 0x3f800000;
  *(undefined8 *)((longlong)param_1 + 0x7d14) = 0;
  lVar5 = FUN_1400f3188(400);
  if (lVar5 == 0) {
    lVar5 = 0;
  }
  else {
    lVar5 = FUN_1400b0e10(lVar5);
  }
  param_1[0xf44] = lVar5 + 0x10;
  plVar4 = (longlong *)param_1[0xf45];
  param_1[0xf45] = lVar5;
  if (plVar4 != (longlong *)0x0) {
    LOCK();
    plVar1 = plVar4 + 1;
    lVar5 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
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
  FUN_140147d3c(param_1 + 0xfa4);
  param_1[0xfa4] = CPaneWaveform::vftable;
  CWnd::CWnd((CWnd *)(param_1 + 0x1040));
  *(undefined ***)(param_1 + 0x1040) = CPaneWaveformRenderTarget::vftable;
  param_1[0x105d] = 0;
  param_1[0x105e] = 0;
  param_1[0x105f] = 0;
  param_1[0x1060] = 0;
  *(undefined4 *)(param_1 + 0x1061) = 0x3f800000;
  *(undefined4 *)((longlong)param_1 + 0x830c) = 0x3f800000;
  param_1[0x1062] = 0;
  param_1[0x1063] = 0;
  param_1[0x1064] = 0;
  param_1[0x1065] = 0;
  param_1[0x1066] = 0;
  param_1[0x1067] = 0;
  param_1[0x1068] = 0;
  param_1[0x1069] = 0;
  param_1[0x106a] = 0;
  param_1[0x106b] = 0;
  *(undefined4 *)(param_1 + 0x106c) = 0;
  *(undefined1 *)((longlong)param_1 + 0x8364) = 0;
  param_1[0x106d] = 0;
  *(undefined1 *)(param_1 + 0x106e) = 0;
  *(undefined4 *)((longlong)param_1 + 0x8374) = 0;
  *(undefined1 *)((longlong)param_1 + 0x8384) = 0;
  *(undefined4 *)(param_1 + 0x1072) = 0;
  FUN_1401645d4(param_1 + 0x1074,0);
  param_1[0x10a9] = 0x2001;
  FUN_140147d3c(param_1 + 0x10aa);
  param_1[0x10aa] = CPaneNoteFilter::vftable;
  CWnd::CWnd((CWnd *)(param_1 + 0x1146));
  param_1[0x1146] = CListCtrl::vftable;
  param_1[0x1163] = 0;
  *(undefined1 *)(param_1 + 0x1164) = 0;
  *(undefined8 *)((longlong)param_1 + 0x8b24) = 0;
  *(undefined8 *)((longlong)param_1 + 0x8b2c) = 0;
  FUN_140102c44(param_1 + 0x1167);
  param_1[0x1169] = 0;
  param_1[0x116a] = 0;
  param_1[0x116b] = 0;
  param_1[0x116c] = 0;
  param_1[0x116d] = 0;
  param_1[0x116e] = 0;
  FUN_14010732c(param_1 + 0x116f);
  param_1[0x116f] = CPaneToolBar::vftable;
  *(undefined4 *)(param_1 + 0x13d9) = 0x3f800000;
  puVar6 = (undefined8 *)FUN_1400f3188(0x70);
  if (puVar6 == (undefined8 *)0x0) {
    puVar6 = (undefined8 *)0x0;
  }
  else {
    *(undefined4 *)(puVar6 + 1) = 1;
    *(undefined4 *)((longlong)puVar6 + 0xc) = 1;
    *puVar6 = std::_Ref_count_obj2<CMargreteCustomWndFrame>::vftable;
    FUN_14008f020(puVar6 + 2,param_1);
  }
  param_1[0x116d] = puVar6 + 2;
  plVar4 = (longlong *)param_1[0x116e];
  param_1[0x116e] = puVar6;
  if (plVar4 != (longlong *)0x0) {
    LOCK();
    plVar1 = plVar4 + 1;
    lVar5 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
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
  return param_1;
}


