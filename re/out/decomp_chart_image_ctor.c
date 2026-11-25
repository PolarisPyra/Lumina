=== FUN_1400237f0 1400237f0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 * FUN_1400237f0(undefined8 *param_1,undefined8 *param_2)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  undefined8 uVar4;
  longlong *plVar5;
  longlong lVar6;
  undefined8 *puVar7;
  undefined8 *puVar8;
  undefined1 auStack_68 [32];
  undefined8 *local_48;
  undefined8 *local_40;
  undefined8 *local_38;
  ulonglong local_30;
  
  local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  *param_1 = CChartRendererGdip::vftable;
  puVar8 = param_1 + 1;
  local_48 = puVar8;
  local_40 = param_1;
  local_38 = param_2;
  puVar7 = (undefined8 *)FUN_1400f3188(0x80);
  local_48 = puVar7;
  if (puVar7 == (undefined8 *)0x0) {
    puVar7 = (undefined8 *)0x0;
  }
  else {
    *puVar7 = 0;
    puVar7[1] = 0;
    *(undefined4 *)(puVar7 + 1) = 1;
    *(undefined4 *)((longlong)puVar7 + 0xc) = 1;
    *puVar7 = std::_Ref_count_obj2<ChuniChartBitmapExporter>::vftable;
    if (param_2[1] != 0) {
      LOCK();
      piVar1 = (int *)(param_2[1] + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    uVar4 = *param_2;
    plVar5 = (longlong *)param_2[1];
    puVar7[2] = ChuniChartBitmapExporter::vftable;
    *(undefined4 *)(puVar7 + 3) = 0x100;
    *(undefined4 *)((longlong)puVar7 + 0x1c) = 4;
    *(undefined4 *)(puVar7 + 4) = 0x60;
    *(undefined4 *)((longlong)puVar7 + 0x24) = 0x20;
    *(undefined4 *)(puVar7 + 5) = 0xc;
    *(undefined4 *)((longlong)puVar7 + 0x2c) = 2;
    *(undefined4 *)(puVar7 + 6) = 1;
    puVar7[7] = 0;
    puVar7[8] = 0;
    if (plVar5 != (longlong *)0x0) {
      LOCK();
      *(int *)(plVar5 + 1) = (int)plVar5[1] + 1;
      UNLOCK();
    }
    puVar7[7] = uVar4;
    puVar7[8] = plVar5;
    puVar7[9] = 0;
    puVar7[10] = 0;
    puVar7[0xb] = 0;
    puVar7[0xc] = 0;
    puVar7[0xd] = 0;
    puVar7[0xe] = 7;
    *(undefined2 *)(puVar7 + 0xb) = 0;
    *(undefined1 *)(puVar7 + 0xf) = 0;
    if (plVar5 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar5 + 1;
      lVar6 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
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
  }
  *puVar8 = 0;
  param_1[2] = 0;
  *puVar8 = puVar7 + 2;
  param_1[2] = puVar7;
  if ((undefined8 **)(param_1[1] + 0x48) != &DAT_140406880) {
    puVar8 = &DAT_140406880;
    if (7 < DAT_140406898) {
      puVar8 = DAT_140406880;
    }
    FUN_14000cf80((undefined8 *)(param_1[1] + 0x48),puVar8,DAT_140406890);
  }
  plVar5 = (longlong *)param_2[1];
  if (plVar5 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar5 + 1;
    lVar6 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar6 == 1) {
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
  return param_1;
}


=== FUN_14002bb20 14002bb20

undefined8 * FUN_14002bb20(undefined8 *param_1,undefined8 param_2)

{
  undefined8 uVar1;
  longlong lVar2;
  HICON pHVar3;
  
  FUN_140102524(param_1,0x1f0);
  *(undefined1 *)(param_1 + 0x2e) = 1;
  param_1[0x2f] = 0;
  param_1[0x30] = 0;
  param_1[0x31] = 0;
  *(undefined1 *)(param_1 + 0x32) = 1;
  param_1[0x33] = 0;
  param_1[0x34] = 0;
  *param_1 = CDialogConvertToImage::vftable;
  CWnd::CWnd((CWnd *)(param_1 + 0x35));
  *(undefined ***)(param_1 + 0x35) = CDarkButton::vftable;
  *(undefined4 *)(param_1 + 0x52) = 0;
  *(undefined2 *)((longlong)param_1 + 0x294) = 0x101;
  CWnd::CWnd((CWnd *)(param_1 + 0x53));
  *(undefined ***)(param_1 + 0x53) = CDarkButton::vftable;
  *(undefined4 *)(param_1 + 0x70) = 0;
  *(undefined2 *)((longlong)param_1 + 900) = 0x101;
  CWnd::CWnd((CWnd *)(param_1 + 0x71));
  *(undefined ***)(param_1 + 0x71) = CStatic::vftable;
  CWnd::CWnd((CWnd *)(param_1 + 0x8e));
  *(undefined ***)(param_1 + 0x8e) = CDarkButton::vftable;
  *(undefined4 *)(param_1 + 0xab) = 0;
  *(undefined2 *)((longlong)param_1 + 0x55c) = 0x101;
  CWnd::CWnd((CWnd *)(param_1 + 0xac));
  *(undefined ***)(param_1 + 0xac) = CDarkButton::vftable;
  *(undefined4 *)(param_1 + 0xc9) = 0;
  *(undefined2 *)((longlong)param_1 + 0x64c) = 0x101;
  CWnd::CWnd((CWnd *)(param_1 + 0xca));
  *(undefined ***)(param_1 + 0xca) = CImagePreviewWnd::vftable;
  param_1[0xe7] = 0;
  param_1[0xe8] = 0;
  param_1[0xe9] = 0;
  param_1[0xea] = 0;
  *(undefined4 *)(param_1 + 0xeb) = 0;
  *(undefined4 *)((longlong)param_1 + 0x75c) = 3;
  uVar1 = FUN_1400c0ea0(&DAT_140406500,0x1f2);
  param_1[0xec] = uVar1;
  param_1[0xed] = 0;
  param_1[0xee] = param_2;
  *(undefined4 *)(param_1 + 0xef) = 0;
  lVar2 = FUN_1401297ac();
  pHVar3 = LoadIconW(*(HINSTANCE *)(lVar2 + 0x18),(LPCWSTR)0x80);
  param_1[0xed] = pHVar3;
  FUN_14002c330(param_1);
  return param_1;
}


=== FUN_140048ee0 140048ee0

void FUN_140048ee0(longlong param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  undefined4 uVar6;
  undefined8 local_18;
  longlong *plStack_10;
  
  local_18 = 0;
  plStack_10 = (longlong *)0x0;
  uVar6 = FUN_14004a930(0,&local_18,0);
  plVar5 = plStack_10;
  *(undefined4 *)(param_1 + 800) = uVar6;
  if (plStack_10 != (longlong *)0x0) {
    LOCK();
    plVar1 = plStack_10 + 1;
    lVar4 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plStack_10)(plStack_10);
      LOCK();
      piVar2 = (int *)((longlong)plVar5 + 0xc);
      iVar3 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar5 + 8))(plVar5);
      }
    }
  }
  return;
}


