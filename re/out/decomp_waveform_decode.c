=== BASS.DLL::BASS_ChannelGetData <- FUN_14000b2e0 14000b2e0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

ulonglong FUN_14000b2e0(undefined8 *param_1,float *param_2)

{
  longlong lVar1;
  int iVar2;
  uint uVar3;
  int iVar4;
  longlong lVar5;
  ulonglong uVar6;
  undefined8 *puVar7;
  ulonglong uVar8;
  undefined1 auStack_98 [32];
  undefined4 local_78;
  undefined8 *local_68;
  int local_60;
  int local_5c;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_98;
  *param_2 = 0.0;
  param_2[2] = 0.0;
  param_2[3] = 0.0;
  if (*(longlong *)(param_2 + 4) != *(longlong *)(param_2 + 6)) {
    *(longlong *)(param_2 + 6) = *(longlong *)(param_2 + 4);
  }
  local_68 = param_1;
  if (param_1[2] == 0) {
LAB_14000b43b:
    uVar6 = FUN_140002a40(param_1);
    return uVar6 & 0xffffffffffffff00;
  }
  puVar7 = param_1;
  if (7 < (ulonglong)param_1[3]) {
    puVar7 = (undefined8 *)*param_1;
  }
  local_78 = 0x80220002;
  iVar2 = BASS_StreamCreateFile(0,puVar7,0,0);
  if (iVar2 == 0) goto LAB_14000b43b;
  BASS_ChannelSetAttribute(iVar2,2,DAT_140398620);
  uVar3 = BASS_ChannelGetLength(iVar2,0);
  uVar8 = (ulonglong)(uVar3 & 0x3ffffff);
  *(ulonglong *)(param_2 + 2) = uVar8;
  lVar1 = *(longlong *)(param_2 + 6);
  lVar5 = *(longlong *)(param_2 + 4);
  uVar6 = lVar1 - lVar5 >> 2;
  if (uVar8 < uVar6) {
    lVar5 = lVar5 + uVar8 * 4;
  }
  else {
    if (uVar8 <= uVar6) goto LAB_14000b3e1;
    if ((ulonglong)(*(longlong *)(param_2 + 8) - lVar5 >> 2) < uVar8) {
      FUN_14000bc00(param_2 + 4,uVar8);
      goto LAB_14000b3e1;
    }
    lVar5 = (uVar8 - uVar6) * 4;
    FUN_1402d2e00(lVar1,0,lVar5);
    lVar5 = lVar5 + lVar1;
  }
  *(longlong *)(param_2 + 6) = lVar5;
LAB_14000b3e1:
  BASS_ChannelGetInfo(iVar2,&local_60);
  *param_2 = (float)((uint)(local_5c * local_60) >> 1);
  iVar4 = BASS_ChannelGetData(iVar2,*(undefined8 *)(param_2 + 4),(int)param_2[2] << 2 | 0x40000000);
  BASS_StreamFree(iVar2);
  FUN_140002a40(param_1);
  return (ulonglong)(iVar4 != -1);
}


=== CPaneWaveform::vftable <- FUN_1400e7d80 1400e7d80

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


=== CPaneWaveform::vftable <- FUN_1400b48c0 1400b48c0

CDockablePane * FUN_1400b48c0(CDockablePane *param_1,ulonglong param_2)

{
  *(undefined ***)param_1 = CPaneWaveform::vftable;
  FUN_1400b4b30(param_1 + 0x4e0);
  CDockablePane::~CDockablePane(param_1);
  if ((param_2 & 1) != 0) {
    if ((param_2 & 4) == 0) {
      FUN_1400f3180();
      return param_1;
    }
    _guard_check_icall(param_1,0x830);
  }
  return param_1;
}


=== CPaneWaveform::vftable <- FUN_1400e8230 1400e8230

void FUN_1400e8230(CFrameWndEx *param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  
  *(undefined ***)param_1 = CMainFrame::vftable;
  plVar4 = *(longlong **)(param_1 + 0x8b48);
  if (plVar4 != (longlong *)0x0) {
    (**(code **)(*plVar4 + 8))(plVar4,1);
  }
  plVar4 = *(longlong **)(param_1 + 0x8b50);
  if (plVar4 != (longlong *)0x0) {
    (**(code **)(*plVar4 + 8))(plVar4,1);
  }
  FUN_140107758(param_1 + 0x8b78);
  plVar4 = *(longlong **)(param_1 + 0x8b70);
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
  plVar4 = *(longlong **)(param_1 + 0x8b60);
  if (plVar4 != (longlong *)0x0) {
    (**(code **)(*plVar4 + 8))(plVar4,1);
  }
  FUN_140102c80(param_1 + 0x8b38);
  *(undefined ***)(param_1 + 0x8550) = CPaneNoteFilter::vftable;
  FUN_140102cc4(param_1 + 0x8a30);
  CDockablePane::~CDockablePane((CDockablePane *)(param_1 + 0x8550));
  *(undefined ***)(param_1 + 0x7d20) = CPaneWaveform::vftable;
  FUN_1400b4b30(param_1 + 0x8200);
  CDockablePane::~CDockablePane((CDockablePane *)(param_1 + 0x7d20));
  *(undefined ***)(param_1 + 0x7450) = CPaneFrontView::vftable;
  FUN_1400afa20(param_1 + 0x7930);
  CDockablePane::~CDockablePane((CDockablePane *)(param_1 + 0x7450));
  *(undefined ***)(param_1 + 0x6d90) = CPaneProofread::vftable;
  *(undefined ***)(param_1 + 0x7278) = CDarkListCtrl::vftable;
  *(undefined ***)(param_1 + 0x7360) = CDarkHeaderCtrl::vftable;
  FUN_140102c58();
  FUN_140102cc4(param_1 + 0x7278);
  CDockablePane::~CDockablePane((CDockablePane *)(param_1 + 0x6d90));
  FUN_140176748(param_1 + 0x6c10);
  FUN_1401744bc(param_1 + 0x67f0);
  FUN_140107758(param_1 + 0x54a0);
  FUN_140107758(param_1 + 0x4150);
  FUN_140107758(param_1 + 0x2e00);
  FUN_140107758(param_1 + 0x1ab0);
  FUN_140171358(param_1 + 0x6f0);
  CFrameWndEx::~CFrameWndEx(param_1);
  return;
}


=== CPaneWaveformRenderTarget::vftable <- FUN_1400b4b30 1400b4b30

void FUN_1400b4b30(undefined8 *param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  
  *param_1 = CPaneWaveformRenderTarget::vftable;
  FUN_140164724(param_1 + 0x34);
  plVar4 = (longlong *)param_1[0x20];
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
  FUN_1400f33c0(param_1);
  return;
}


