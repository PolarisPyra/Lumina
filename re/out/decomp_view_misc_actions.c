=== FUN_1400ac1e0 1400ac1e0

undefined1 FUN_1400ac1e0(longlong param_1)

{
  *(undefined1 *)(param_1 + 0x78) = 1;
  return 0;
}


=== FUN_1400ac1f0 1400ac1f0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400ac1f0(longlong param_1)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  int iVar6;
  longlong *plVar7;
  undefined8 uVar8;
  longlong lVar9;
  undefined4 uVar10;
  char cVar11;
  bool bVar12;
  undefined1 auStack_408 [32];
  undefined4 local_3e8;
  longlong local_3d8;
  longlong *plStack_3d0;
  longlong local_3c8;
  longlong *plStack_3c0;
  undefined **local_3b8 [53];
  float local_210;
  undefined4 local_20c;
  undefined **local_208 [29];
  undefined **local_120;
  undefined **local_118 [30];
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_408;
  if (*(char *)(param_1 + 0x78) == '\0') {
    return;
  }
  lVar4 = *(longlong *)(*(longlong *)(*(longlong *)(param_1 + 0x68) + 0xe8) + 400);
  if ((*(int *)(lVar4 + 0x10) < 1) && (*(longlong *)(lVar4 + 0x28) != *(longlong *)(lVar4 + 0x30)))
  {
    FUN_140020260();
    *(undefined8 *)(lVar4 + 0x30) = *(undefined8 *)(lVar4 + 0x28);
  }
  *(int *)(lVar4 + 0x10) = *(int *)(lVar4 + 0x10) + 1;
  iVar6 = *(int *)(param_1 + 0x50);
  if (iVar6 == 1) {
    local_3d8 = 0;
    plStack_3d0 = (longlong *)0x0;
    local_3e8 = 0;
    local_3d8 = FUN_1402cebe8(*(undefined8 *)(param_1 + 0x58),0,
                              &ChuniChartObject::RTTI_Type_Descriptor,
                              &ChuniNote::RTTI_Type_Descriptor);
    if (local_3d8 == 0) {
      local_3d8 = 0;
      plStack_3d0 = (longlong *)0x0;
    }
    else {
      if (*(longlong *)(param_1 + 0x60) != 0) {
        LOCK();
        piVar1 = (int *)(*(longlong *)(param_1 + 0x60) + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      plStack_3d0 = *(longlong **)(param_1 + 0x60);
    }
    plVar5 = plStack_3d0;
    if (local_3d8 == 0) {
      if (plStack_3d0 == (longlong *)0x0) {
        return;
      }
      LOCK();
      plVar7 = plStack_3d0 + 1;
      lVar4 = *plVar7;
      *(int *)plVar7 = (int)*plVar7 + -1;
      UNLOCK();
      if ((int)lVar4 != 1) {
        return;
      }
      (**(code **)*plStack_3d0)(plStack_3d0);
      LOCK();
      piVar1 = (int *)((longlong)plVar5 + 0xc);
      iVar6 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar6 == 1) {
        (**(code **)(*plVar5 + 8))(plVar5);
        return;
      }
      return;
    }
    iVar6 = *(int *)(local_3d8 + 0x24);
    if (iVar6 == 10) {
      if (*(int *)(local_3d8 + 0x28) != 1) {
        if (*(int *)(local_3d8 + 0x28) != 5) goto LAB_1400ac471;
        local_3c8 = 0;
        plStack_3c0 = (longlong *)0x0;
        lVar4 = *(longlong *)(local_3d8 + 0x78);
        if (lVar4 != 0) {
          iVar6 = *(int *)(lVar4 + 8);
          do {
            if (iVar6 == 0) goto LAB_1400ac3ad;
            LOCK();
            iVar3 = *(int *)(lVar4 + 8);
            bVar12 = iVar6 == iVar3;
            if (bVar12) {
              *(int *)(lVar4 + 8) = iVar6 + 1;
            }
            else {
              iVar6 = iVar3;
            }
            UNLOCK();
          } while (!bVar12);
          local_3c8 = *(longlong *)(local_3d8 + 0x70);
          plStack_3c0 = *(longlong **)(local_3d8 + 0x78);
        }
LAB_1400ac3ad:
        if (local_3c8 != 0) {
          uVar10 = DAT_1404066d0;
          if (*(int *)(local_3c8 + 0x44) != 0x7fffffff) {
            uVar10 = 0x7fffffff;
          }
          FUN_1400c7920(*(undefined8 *)(*(longlong *)(param_1 + 0x68) + 0xe8),&local_3c8,uVar10);
          RedrawWindow(*(HWND *)(*(longlong *)(param_1 + 0x68) + 0x40),(RECT *)0x0,(HRGN)0x0,0x105);
        }
        plVar7 = plStack_3c0;
        if (plStack_3c0 != (longlong *)0x0) {
          LOCK();
          plVar2 = plStack_3c0 + 1;
          lVar4 = *plVar2;
          *(int *)plVar2 = (int)*plVar2 + -1;
          UNLOCK();
          if ((int)lVar4 == 1) {
            (**(code **)*plStack_3c0)(plStack_3c0);
            LOCK();
            piVar1 = (int *)((longlong)plVar7 + 0xc);
            iVar6 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar6 == 1) {
              (**(code **)(*plVar7 + 8))(plVar7);
            }
          }
        }
        goto joined_r0x0001400aca25;
      }
      uVar10 = 0;
      if (*(int *)(local_3d8 + 0x44) == 0) {
        uVar10 = DAT_1404066d0;
      }
      FUN_1400c7920(*(undefined8 *)(*(longlong *)(param_1 + 0x68) + 0xe8),&local_3d8,uVar10);
    }
    else {
      if ((iVar6 - 8U < 2) && (*(int *)(local_3d8 + 0x28) - 5U < 2)) {
        cVar11 = (*(int *)(local_3d8 + 0x28) != 6) + '\x05';
      }
      else {
LAB_1400ac471:
        if (((iVar6 != 6) && (iVar6 != 9)) || (1 < *(int *)(local_3d8 + 0x28) - 2U))
        goto joined_r0x0001400aca25;
        cVar11 = (*(int *)(local_3d8 + 0x28) != 3) + '\x02';
      }
      FUN_1400c7520(*(undefined8 *)(*(longlong *)(param_1 + 0x68) + 0xe8),&local_3d8,cVar11);
    }
    RedrawWindow(*(HWND *)(*(longlong *)(param_1 + 0x68) + 0x40),(RECT *)0x0,(HRGN)0x0,0x105);
    plVar5 = plStack_3d0;
  }
  else if (iVar6 == 0xc) {
    local_3d8 = 0;
    plStack_3d0 = (longlong *)0x0;
    uVar8 = 0;
    local_3e8 = 0;
    local_3d8 = FUN_1402cebe8(*(undefined8 *)(param_1 + 0x58),0,
                              &ChuniChartObject::RTTI_Type_Descriptor,
                              &ChuniChartEventBPMChange::RTTI_Type_Descriptor);
    if (local_3d8 == 0) {
      local_3d8 = 0;
      plStack_3d0 = (longlong *)0x0;
    }
    else {
      if (*(longlong *)(param_1 + 0x60) != 0) {
        LOCK();
        piVar1 = (int *)(*(longlong *)(param_1 + 0x60) + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      plStack_3d0 = *(longlong **)(param_1 + 0x60);
    }
    plVar5 = plStack_3d0;
    lVar4 = local_3d8;
    FUN_1402d2e00(local_3b8,0,0x388);
    plVar7 = (longlong *)FUN_14010423c();
    if (plVar7 != (longlong *)0x0) {
      uVar8 = (**(code **)(*plVar7 + 0xe8))(plVar7);
    }
    FUN_14003a980(local_3b8,uVar8);
    local_210 = (float)*(double *)(lVar4 + 0x28);
    lVar9 = FUN_1400ff748(local_3b8);
    if (lVar9 == 1) {
      FUN_1400c7d40(*(undefined8 *)(*(longlong *)(param_1 + 0x68) + 0xe8),
                    *(undefined4 *)(lVar4 + 0x20),(double)local_210);
      RedrawWindow(*(HWND *)(*(longlong *)(param_1 + 0x68) + 0x40),(RECT *)0x0,(HRGN)0x0,0x105);
    }
    local_3b8[0] = CDialogInsertBPMEvent::vftable;
    local_120 = CDarkSpinButtonCtrl::vftable;
    FUN_140102d4c(&local_120);
    local_208[0] = CDarkEdit::vftable;
    FUN_140128dac(local_208);
    FUN_140004cf0(local_3b8);
  }
  else if (iVar6 == 10) {
    local_3d8 = 0;
    plStack_3d0 = (longlong *)0x0;
    uVar8 = 0;
    local_3e8 = 0;
    local_3d8 = FUN_1402cebe8(*(undefined8 *)(param_1 + 0x58),0,
                              &ChuniChartObject::RTTI_Type_Descriptor,
                              &ChuniChartEventTimeline::RTTI_Type_Descriptor);
    if (local_3d8 == 0) {
      local_3d8 = 0;
      plStack_3d0 = (longlong *)0x0;
    }
    else {
      if (*(longlong *)(param_1 + 0x60) != 0) {
        LOCK();
        piVar1 = (int *)(*(longlong *)(param_1 + 0x60) + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      plStack_3d0 = *(longlong **)(param_1 + 0x60);
    }
    plVar5 = plStack_3d0;
    lVar4 = local_3d8;
    FUN_1402d2e00(local_3b8,0,0x388);
    plVar7 = (longlong *)FUN_14010423c();
    if (plVar7 != (longlong *)0x0) {
      uVar8 = (**(code **)(*plVar7 + 0xe8))(plVar7);
    }
    FUN_14003eea0(local_3b8,uVar8);
    local_210 = (float)*(double *)(lVar4 + 0x28);
    lVar9 = FUN_1400ff748(local_3b8);
    if (lVar9 == 1) {
      FUN_1400c8780(*(undefined8 *)(*(longlong *)(param_1 + 0x68) + 0xe8),
                    *(undefined4 *)(lVar4 + 0x20),(double)local_210,*(undefined4 *)(lVar4 + 0x24));
      RedrawWindow(*(HWND *)(*(longlong *)(param_1 + 0x68) + 0x40),(RECT *)0x0,(HRGN)0x0,0x105);
    }
    local_3b8[0] = CDialogInsertTimelineSpeedEvent::vftable;
    local_120 = CDarkSpinButtonCtrl::vftable;
    FUN_140102d4c(&local_120);
    local_208[0] = CDarkEdit::vftable;
    FUN_140128dac(local_208);
    FUN_140004cf0(local_3b8);
  }
  else if (iVar6 == 0xb) {
    local_3d8 = 0;
    plStack_3d0 = (longlong *)0x0;
    uVar8 = 0;
    local_3e8 = 0;
    local_3d8 = FUN_1402cebe8(*(undefined8 *)(param_1 + 0x58),0,
                              &ChuniChartObject::RTTI_Type_Descriptor,
                              &ChuniChartEventNoteSpeedModifier::RTTI_Type_Descriptor);
    if (local_3d8 == 0) {
      local_3d8 = 0;
      plStack_3d0 = (longlong *)0x0;
    }
    else {
      if (*(longlong *)(param_1 + 0x60) != 0) {
        LOCK();
        piVar1 = (int *)(*(longlong *)(param_1 + 0x60) + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      plStack_3d0 = *(longlong **)(param_1 + 0x60);
    }
    plVar5 = plStack_3d0;
    lVar4 = local_3d8;
    FUN_1402d2e00(local_3b8,0,0x388);
    plVar7 = (longlong *)FUN_14010423c();
    if (plVar7 != (longlong *)0x0) {
      uVar8 = (**(code **)(*plVar7 + 0xe8))(plVar7);
    }
    FUN_14003ce40(local_3b8,uVar8);
    local_210 = (float)*(double *)(lVar4 + 0x28);
    lVar9 = FUN_1400ff748(local_3b8);
    if (lVar9 == 1) {
      FUN_1400c8b40(*(undefined8 *)(*(longlong *)(param_1 + 0x68) + 0xe8),
                    *(undefined4 *)(lVar4 + 0x20),(double)local_210);
      RedrawWindow(*(HWND *)(*(longlong *)(param_1 + 0x68) + 0x40),(RECT *)0x0,(HRGN)0x0,0x105);
    }
    local_3b8[0] = CDialogInsertNoteSpeedEvent::vftable;
    local_120 = CDarkSpinButtonCtrl::vftable;
    FUN_140102d4c(&local_120);
    local_208[0] = CDarkEdit::vftable;
    FUN_140128dac(local_208);
    FUN_140004cf0(local_3b8);
  }
  else {
    if (iVar6 != 0xd) goto LAB_1400aca55;
    local_3d8 = 0;
    plStack_3d0 = (longlong *)0x0;
    uVar8 = 0;
    local_3e8 = 0;
    local_3d8 = FUN_1402cebe8(*(undefined8 *)(param_1 + 0x58),0,
                              &ChuniChartObject::RTTI_Type_Descriptor,
                              &ChuniChartEventBeatChange::RTTI_Type_Descriptor);
    if (local_3d8 == 0) {
      local_3d8 = 0;
      plStack_3d0 = (longlong *)0x0;
    }
    else {
      if (*(longlong *)(param_1 + 0x60) != 0) {
        LOCK();
        piVar1 = (int *)(*(longlong *)(param_1 + 0x60) + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      plStack_3d0 = *(longlong **)(param_1 + 0x60);
    }
    plVar5 = plStack_3d0;
    lVar4 = local_3d8;
    FUN_1402d2e00(local_3b8,0,0x390);
    plVar7 = (longlong *)FUN_14010423c();
    if (plVar7 != (longlong *)0x0) {
      uVar8 = (**(code **)(*plVar7 + 0xe8))(plVar7);
    }
    FUN_140039d40(local_3b8,uVar8);
    local_20c = *(undefined4 *)(lVar4 + 0x28);
    local_210 = *(float *)(lVar4 + 0x24);
    lVar9 = FUN_1400ff748(local_3b8);
    if (lVar9 == 1) {
      FUN_1400c80f0(*(undefined8 *)(*(longlong *)(param_1 + 0x68) + 0xe8),
                    *(undefined4 *)(lVar4 + 0x20),local_210,local_20c);
      RedrawWindow(*(HWND *)(*(longlong *)(param_1 + 0x68) + 0x40),(RECT *)0x0,(HRGN)0x0,0x105);
    }
    local_3b8[0] = CDialogInsertBeatEvent::vftable;
    local_118[0] = CDarkComboBox::vftable;
    FUN_140128d84(local_118);
    local_208[0] = CDarkComboBox::vftable;
    FUN_140128d84(local_208);
    FUN_140004cf0(local_3b8);
  }
joined_r0x0001400aca25:
  if (plVar5 != (longlong *)0x0) {
    LOCK();
    plVar7 = plVar5 + 1;
    lVar4 = *plVar7;
    *(int *)plVar7 = (int)*plVar7 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar5)(plVar5);
      LOCK();
      piVar1 = (int *)((longlong)plVar5 + 0xc);
      iVar6 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar6 == 1) {
        (**(code **)(*plVar5 + 8))(plVar5);
      }
    }
  }
LAB_1400aca55:
  FUN_1400cfeb0(*(undefined8 *)(*(longlong *)(param_1 + 0x68) + 0xe8));
  return;
}


=== FUN_1400a7580 1400a7580

undefined8 FUN_1400a7580(longlong *param_1,byte param_2)

{
  if ((param_2 & 4) == 0) {
    return 0;
  }
  (**(code **)(*param_1 + 0x88))();
  return 1;
}


=== FUN_1400a75a0 1400a75a0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400a75a0(longlong param_1,undefined8 param_2,undefined8 param_3)

{
  int *piVar1;
  longlong *plVar2;
  float fVar3;
  longlong lVar4;
  longlong *plVar5;
  int iVar6;
  int iStackX_1c;
  undefined1 auStack_88 [32];
  undefined4 local_68;
  undefined1 local_58 [24];
  int local_40;
  longlong local_38;
  longlong *plStack_30;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_88;
  local_38 = 0;
  plStack_30 = (longlong *)0x0;
  local_68 = 0;
  local_38 = FUN_1402cebe8(*(undefined8 *)(param_1 + 0x58),0,&ChuniChartObject::RTTI_Type_Descriptor
                           ,&ChuniNote::RTTI_Type_Descriptor);
  if (local_38 == 0) {
    local_38 = 0;
    plStack_30 = (longlong *)0x0;
  }
  else {
    if (*(longlong *)(param_1 + 0x60) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x60) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    plStack_30 = *(longlong **)(param_1 + 0x60);
  }
  lVar4 = local_38;
  if (local_38 != 0) {
    fVar3 = *(float *)(*(longlong *)(param_1 + 0x68) + 0x3d8);
    iStackX_1c = (int)((ulonglong)param_3 >> 0x20);
    FUN_140010460(*(longlong *)(param_1 + 0x68) + 0x108,local_58,(int)((float)(int)param_3 * fVar3),
                  (int)((float)iStackX_1c * fVar3));
    local_40 = local_40 - *(int *)(lVar4 + 0x4c);
    iVar6 = 0;
    if (-1 < local_40) {
      iVar6 = local_40;
    }
    FUN_1400c7920(*(undefined8 *)(*(longlong *)(param_1 + 0x68) + 0xe8),&local_38,iVar6);
    RedrawWindow(*(HWND *)(*(longlong *)(param_1 + 0x68) + 0x40),(RECT *)0x0,(HRGN)0x0,0x105);
  }
  plVar5 = plStack_30;
  if (plStack_30 != (longlong *)0x0) {
    LOCK();
    plVar2 = plStack_30 + 1;
    lVar4 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plStack_30)(plStack_30);
      LOCK();
      piVar1 = (int *)((longlong)plVar5 + 0xc);
      iVar6 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar6 == 1) {
        (**(code **)(*plVar5 + 8))(plVar5);
      }
    }
  }
  return;
}


=== FUN_1400a7720 1400a7720

undefined8 FUN_1400a7720(void)

{
  return 0x7f85;
}


=== FUN_1400aba60 1400aba60

ulonglong FUN_1400aba60(undefined8 param_1,undefined8 param_2,longlong param_3)

{
  uint uVar1;
  uint3 uVar2;
  
  uVar1 = *(int *)(param_3 + 0x48) - 0x11;
  uVar2 = (uint3)(uVar1 >> 8);
  if (uVar1 < 4) {
    return CONCAT71((uint7)uVar2,1);
  }
  return (ulonglong)CONCAT31(uVar2,*(int *)(param_3 + 0x48) == 0x15);
}


=== FUN_1400aba80 1400aba80

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

ulonglong FUN_1400aba80(longlong param_1,undefined8 param_2,undefined8 param_3)

{
  uint *puVar1;
  int *piVar2;
  float fVar3;
  uint uVar4;
  int iVar5;
  BOOL BVar6;
  undefined4 extraout_var;
  undefined4 extraout_var_00;
  ulonglong uVar7;
  undefined4 extraout_var_01;
  WPARAM wParam;
  int iStackX_1c;
  undefined1 auStack_b8 [32];
  undefined *local_98;
  undefined4 local_90;
  undefined1 local_88;
  undefined1 local_78 [72];
  int local_30;
  longlong *local_20;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_b8;
  iVar5 = *(int *)(param_1 + 0x50);
  if (iVar5 == 0x14) {
    BVar6 = PostMessageW(*(HWND *)(*(longlong *)(param_1 + 0x68) + 0x40),0x115,0,0);
    uVar7 = CONCAT44(extraout_var,BVar6);
    goto LAB_1400abbd9;
  }
  if (iVar5 == 0x15) {
    BVar6 = PostMessageW(*(HWND *)(*(longlong *)(param_1 + 0x68) + 0x40),0x115,1,0);
    uVar7 = CONCAT44(extraout_var_00,BVar6);
    goto LAB_1400abbd9;
  }
  uVar7 = (ulonglong)(iVar5 - 0x12U);
  if (1 < iVar5 - 0x12U) goto LAB_1400abbd9;
  iStackX_1c = (int)((ulonglong)param_3 >> 0x20);
  local_88 = 0;
  local_90 = 0;
  local_98 = &DAT_1404067a8;
  fVar3 = *(float *)(*(longlong *)(param_1 + 0x68) + 0x3d8);
  uVar7 = FUN_14000db10(*(longlong *)(param_1 + 0x68) + 0x108,local_78,
                        (int)((float)(int)param_3 * fVar3),(int)((float)iStackX_1c * fVar3));
  iVar5 = *(int *)(param_1 + 0x50);
  if (iVar5 == local_30) {
    if (iVar5 == 0x12) {
      wParam = 2;
    }
    else {
      if (iVar5 != 0x13) goto LAB_1400abb90;
      wParam = 3;
    }
    BVar6 = PostMessageW(*(HWND *)(*(longlong *)(param_1 + 0x68) + 0x40),0x115,wParam,0);
    uVar7 = CONCAT44(extraout_var_01,BVar6);
  }
LAB_1400abb90:
  if (local_20 != (longlong *)0x0) {
    LOCK();
    puVar1 = (uint *)(local_20 + 1);
    uVar4 = *puVar1;
    uVar7 = (ulonglong)uVar4;
    *puVar1 = *puVar1 - 1;
    UNLOCK();
    if (uVar4 == 1) {
      uVar7 = (**(code **)*local_20)(local_20);
      LOCK();
      piVar2 = (int *)((longlong)local_20 + 0xc);
      iVar5 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar5 == 1) {
        uVar7 = (**(code **)(*local_20 + 8))(local_20);
      }
    }
  }
LAB_1400abbd9:
  return uVar7 & 0xffffffffffffff00;
}


=== FUN_1400abc00 1400abc00

undefined8 FUN_1400abc00(longlong param_1)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  
  if (*(int *)(param_1 + 0x50) != 0x11) {
    return 0;
  }
  lVar4 = *(longlong *)(param_1 + 0x68);
  if (*(longlong *)(lVar4 + 0x100) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(lVar4 + 0x100) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  plVar5 = *(longlong **)(lVar4 + 0x100);
  *(undefined4 *)(param_1 + 0x78) = *(undefined4 *)(*(longlong *)(lVar4 + 0xf8) + 0x40);
  if (plVar5 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar5 + 1;
    lVar4 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar5)(plVar5);
      LOCK();
      piVar1 = (int *)((longlong)plVar5 + 0xc);
      iVar3 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar5 + 8))(plVar5);
      }
    }
  }
  return 1;
}


=== FUN_1400abc90 1400abc90

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1400abc90(longlong param_1,undefined8 param_2,undefined8 param_3)

{
  longlong *plVar1;
  int *piVar2;
  float fVar3;
  longlong lVar4;
  longlong *plVar5;
  int iVar6;
  longlong *plVar7;
  int iVar8;
  int iVar9;
  bool bVar10;
  double dVar11;
  int iStackX_1c;
  undefined1 auStack_118 [32];
  undefined4 local_f8;
  undefined4 uStack_f4;
  undefined8 local_f0;
  undefined8 uStack_e8;
  undefined8 local_e0;
  undefined8 uStack_d8;
  undefined8 local_d0;
  undefined8 uStack_c8;
  undefined8 local_c0;
  int local_b8;
  undefined1 local_a8 [20];
  int local_94;
  int local_8c;
  int local_84;
  int local_7c;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_118;
  bVar10 = false;
  local_f8 = 0;
  if (*(int *)(param_1 + 0x50) == 0x11) {
    lVar4 = *(longlong *)(param_1 + 0x68);
    if ((float)((uint)((float)*(int *)(param_1 + 0x38) -
                      (float)(int)param_3 * *(float *)(lVar4 + 0x3d8)) & _DAT_140398970) <=
        DAT_1403987cc) {
      local_c0 = 0;
      local_b8 = 0;
      local_f0 = 0;
      uStack_e8 = 0;
      local_e0 = 0;
      uStack_d8 = 0;
      local_d0 = 0;
      uStack_c8 = 0;
      if ((*(longlong *)(lVar4 + 0x110) != 0) && (*(longlong *)(lVar4 + 0x128) != 0)) {
        FUN_14001b080(lVar4 + 0x108,*(longlong *)(lVar4 + 0x110),&local_f0);
      }
      iVar9 = local_b8;
      FUN_14001b320(lVar4 + 0x108,local_a8,&local_f0);
      lVar4 = *(longlong *)(param_1 + 0x68);
      iStackX_1c = (int)((ulonglong)param_3 >> 0x20);
      fVar3 = *(float *)(lVar4 + 0x3d8);
      if (*(longlong *)(lVar4 + 0x100) != 0) {
        LOCK();
        piVar2 = (int *)(*(longlong *)(lVar4 + 0x100) + 8);
        *piVar2 = *piVar2 + 1;
        UNLOCK();
      }
      plVar5 = *(longlong **)(lVar4 + 0x100);
      dVar11 = (double)iVar9 * _DAT_140398688;
      if ((double)*(int *)(*(longlong *)(lVar4 + 0xf8) + 0x44) <= dVar11) {
        plVar7 = (longlong *)CONCAT44(uStack_f4,local_f8);
      }
      else {
        lVar4 = *(longlong *)(param_1 + 0x68);
        if (*(longlong *)(lVar4 + 0x100) != 0) {
          LOCK();
          piVar2 = (int *)(*(longlong *)(lVar4 + 0x100) + 8);
          *piVar2 = *piVar2 + 1;
          UNLOCK();
        }
        bVar10 = true;
        plVar7 = *(longlong **)(lVar4 + 0x100);
        dVar11 = (double)*(int *)(*(longlong *)(lVar4 + 0xf8) + 0x44);
      }
      iVar8 = (int)((double)iVar9 + dVar11);
      if ((bVar10) && (plVar7 != (longlong *)0x0)) {
        LOCK();
        plVar1 = plVar7 + 1;
        lVar4 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*plVar7)(plVar7);
          LOCK();
          piVar2 = (int *)((longlong)plVar7 + 0xc);
          iVar6 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plVar7 + 8))(plVar7);
          }
        }
      }
      if (plVar5 != (longlong *)0x0) {
        LOCK();
        plVar7 = plVar5 + 1;
        lVar4 = *plVar7;
        *(int *)plVar7 = (int)*plVar7 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*plVar5)(plVar5);
          LOCK();
          piVar2 = (int *)((longlong)plVar5 + 0xc);
          iVar6 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plVar5 + 8))(plVar5);
          }
        }
      }
      iVar6 = ((iVar8 - iVar9) *
              (((int)((float)iStackX_1c * fVar3) - *(int *)(param_1 + 0x4c)) - local_84)) /
              (((local_94 - local_8c) - local_84) + local_7c);
      if (iVar8 < iVar6) {
        iVar6 = iVar8;
      }
      else if (iVar6 < 0) {
        iVar6 = 0;
      }
      iVar9 = (iVar8 - iVar6) - iVar9;
    }
    else {
      iVar9 = *(int *)(param_1 + 0x78);
    }
    lVar4 = *(longlong *)(param_1 + 0x68);
    if (*(longlong *)(lVar4 + 0x100) != 0) {
      LOCK();
      piVar2 = (int *)(*(longlong *)(lVar4 + 0x100) + 8);
      *piVar2 = *piVar2 + 1;
      UNLOCK();
    }
    plVar5 = *(longlong **)(lVar4 + 0x100);
    *(int *)(*(longlong *)(lVar4 + 0xf8) + 0x40) = iVar9;
    if (plVar5 != (longlong *)0x0) {
      LOCK();
      plVar7 = plVar5 + 1;
      lVar4 = *plVar7;
      *(int *)plVar7 = (int)*plVar7 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*plVar5)(plVar5);
        LOCK();
        piVar2 = (int *)((longlong)plVar5 + 0xc);
        iVar9 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar9 == 1) {
          (**(code **)(*plVar5 + 8))(plVar5);
        }
      }
    }
    RedrawWindow(*(HWND *)(*(longlong *)(param_1 + 0x68) + 0x40),(RECT *)0x0,(HRGN)0x0,0x105);
  }
  return;
}


=== FUN_1400abfa0 1400abfa0

void FUN_1400abfa0(longlong param_1)

{
  if (*(int *)(param_1 + 0x50) == 0x11) {
    FUN_1400dd3a0(*(undefined8 *)(param_1 + 0x68));
                    /* WARNING: Could not recover jumptable at 0x0001400abfd0. Too many branches */
                    /* WARNING: Treating indirect jump as call */
    RedrawWindow(*(HWND *)(*(longlong *)(param_1 + 0x68) + 0x40),(RECT *)0x0,(HRGN)0x0,0x105);
    return;
  }
  return;
}


=== FUN_1400abfe0 1400abfe0

void FUN_1400abfe0(longlong param_1)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  undefined4 uVar4;
  longlong lVar5;
  longlong *plVar6;
  
  if (*(int *)(param_1 + 0x50) == 0x11) {
    lVar5 = *(longlong *)(param_1 + 0x68);
    uVar4 = *(undefined4 *)(param_1 + 0x78);
    if (*(longlong *)(lVar5 + 0x100) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(lVar5 + 0x100) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    plVar6 = *(longlong **)(lVar5 + 0x100);
    *(undefined4 *)(*(longlong *)(lVar5 + 0xf8) + 0x40) = uVar4;
    if (plVar6 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar6 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar6)(plVar6);
        LOCK();
        piVar1 = (int *)((longlong)plVar6 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar6 + 8))(plVar6);
        }
      }
    }
    FUN_1400dd3a0(*(undefined8 *)(param_1 + 0x68));
    RedrawWindow(*(HWND *)(*(longlong *)(param_1 + 0x68) + 0x40),(RECT *)0x0,(HRGN)0x0,0x105);
  }
  return;
}


