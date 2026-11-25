=== FUN_14003a260 14003a260

undefined8 * FUN_14003a260(undefined8 *param_1)

{
  FUN_140102524(param_1,0x218,0);
  *(undefined1 *)(param_1 + 0x2e) = 1;
  param_1[0x2f] = 0;
  param_1[0x30] = 0;
  param_1[0x31] = 0;
  *(undefined1 *)(param_1 + 0x32) = 1;
  param_1[0x33] = 0;
  param_1[0x34] = 0;
  *param_1 = CDialogInsertBookmark::vftable;
  *(undefined1 *)(param_1 + 0x35) = 0;
  param_1[0x36] = 0;
  param_1[0x37] = 0;
  param_1[0x38] = 0;
  CWnd::CWnd((CWnd *)(param_1 + 0x39));
  *(undefined ***)(param_1 + 0x39) = CDarkEdit::vftable;
  CWnd::CWnd((CWnd *)(param_1 + 0x56));
  *(undefined ***)(param_1 + 0x56) = CDarkEdit::vftable;
  CWnd::CWnd((CWnd *)(param_1 + 0x73));
  *(undefined ***)(param_1 + 0x73) = CDarkButton::vftable;
  *(undefined4 *)(param_1 + 0x90) = 0;
  *(undefined2 *)((longlong)param_1 + 0x484) = 0x101;
  FUN_14012d74c(param_1 + 0x91);
  return param_1;
}


=== FUN_140048df0 140048df0

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

int * FUN_140048df0(longlong param_1,int *param_2,int param_3)

{
  int iVar1;
  longlong lVar2;
  longlong *plVar3;
  int iVar4;
  int iVar5;
  int iVar6;
  double dVar7;
  double dVar8;
  
  dVar7 = DAT_140398678;
  param_2[0] = 0;
  param_2[1] = 0;
  if (param_3 != 0) {
    plVar3 = *(longlong **)(param_1 + 0x370);
    iVar4 = 0;
    iVar5 = 0;
    if (plVar3 != *(longlong **)(param_1 + 0x378)) {
      iVar4 = 0;
      do {
        lVar2 = *plVar3;
        iVar1 = *(int *)(lVar2 + 0x20);
        iVar6 = (int)((double)((iVar1 - iVar4) * 0x780) * dVar7) + iVar5;
        if (param_3 <= iVar6) break;
        plVar3 = plVar3 + 2;
        dVar7 = (double)*(int *)(lVar2 + 0x24) / (double)*(int *)(lVar2 + 0x28);
        iVar4 = iVar1;
        iVar5 = iVar6;
      } while (plVar3 != *(longlong **)(param_1 + 0x378));
    }
    dVar8 = dVar7 * DAT_140398750;
    *param_2 = iVar4 - (int)(((double)(param_3 - iVar5) / _DAT_140398840) / dVar7);
    param_2[1] = (param_3 - iVar5) % (int)dVar8;
  }
  return param_2;
}


=== FUN_140048b30 140048b30

double FUN_140048b30(longlong param_1,int param_2)

{
  double dVar1;
  int iVar2;
  int iVar3;
  longlong *plVar4;
  double dVar5;
  double dVar6;
  
  dVar6 = 0.0;
  iVar3 = 0;
  dVar1 = DAT_140398708;
  for (plVar4 = *(longlong **)(param_1 + 0x358); plVar4 != *(longlong **)(param_1 + 0x360);
      plVar4 = plVar4 + 2) {
    iVar2 = *(int *)(*plVar4 + 0x20);
    if (param_2 < iVar2) break;
    dVar5 = dVar1 * DAT_140398650;
    dVar1 = *(double *)(*plVar4 + 0x28);
    dVar6 = dVar6 + ((double)(iVar2 - iVar3) / DAT_140398750) / (dVar5 / DAT_1403986f8);
    iVar3 = iVar2;
  }
  return ((double)(param_2 - iVar3) / DAT_140398750) / ((dVar1 * DAT_140398650) / DAT_1403986f8) +
         dVar6;
}


=== FUN_1400ca5b0 1400ca5b0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400ca5b0(longlong param_1,longlong *param_2)

{
  longlong *plVar1;
  longlong lVar2;
  undefined4 *puVar3;
  undefined4 uVar4;
  undefined4 uVar5;
  longlong lVar6;
  longlong lVar7;
  longlong *plVar8;
  longlong *plVar9;
  undefined1 auStack_58 [32];
  longlong *local_38;
  ulonglong local_30;
  
  local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_58;
  lVar2 = *(longlong *)(param_1 + 0x180);
  plVar9 = *(longlong **)(lVar2 + 0x3d8);
  do {
    local_38 = param_2;
    if (plVar9 == *(longlong **)(lVar2 + 0x3e0)) {
      puVar3 = *(undefined4 **)(lVar2 + 0x3e0);
      if (puVar3 == *(undefined4 **)(lVar2 + 1000)) {
        FUN_140060310(lVar2 + 0x3d8,puVar3,param_2);
      }
      else {
        uVar4 = *(undefined4 *)((longlong)param_2 + 4);
        lVar6 = param_2[1];
        uVar5 = *(undefined4 *)((longlong)param_2 + 0xc);
        *puVar3 = (int)*param_2;
        puVar3[1] = uVar4;
        puVar3[2] = (int)lVar6;
        puVar3[3] = uVar5;
        puVar3[4] = (int)param_2[2];
        FUN_1400034a0(puVar3 + 6,param_2 + 3);
        puVar3[0xe] = (int)param_2[7];
        *(longlong *)(lVar2 + 0x3e0) = *(longlong *)(lVar2 + 0x3e0) + 0x40;
      }
      (*(code *)**(undefined8 **)(lVar2 + 0x3d0))((undefined8 *)(lVar2 + 0x3d0));
      *(undefined1 *)(*(longlong *)(param_1 + 400) + 0x1c) = 1;
      FUN_1400f0770(*(undefined8 *)(param_1 + 400));
LAB_1400ca6e3:
      FUN_140002a40(param_2 + 3);
      return 1;
    }
    if ((*param_2 == *plVar9) && (param_2[1] == plVar9[1])) {
      lVar2 = plVar9[2];
      lVar6 = param_2[2];
      uVar4 = *(undefined4 *)((longlong)param_2 + 4);
      lVar7 = param_2[1];
      uVar5 = *(undefined4 *)((longlong)param_2 + 0xc);
      *(int *)plVar9 = (int)*param_2;
      *(undefined4 *)((longlong)plVar9 + 4) = uVar4;
      *(int *)(plVar9 + 1) = (int)lVar7;
      *(undefined4 *)((longlong)plVar9 + 0xc) = uVar5;
      *(int *)(plVar9 + 2) = (int)param_2[2];
      plVar1 = param_2 + 3;
      if (plVar9 + 3 != plVar1) {
        plVar8 = plVar1;
        if (7 < (ulonglong)param_2[6]) {
          plVar8 = (longlong *)*plVar1;
        }
        FUN_14000cf80(plVar9 + 3,plVar8,param_2[5]);
      }
      *(int *)(plVar9 + 7) = (int)param_2[7];
      if ((int)lVar2 == (int)lVar6) {
        FUN_140002a40(plVar1);
        return 0;
      }
      (*(code *)**(undefined8 **)(*(longlong *)(param_1 + 0x180) + 0x3d0))();
      goto LAB_1400ca6e3;
    }
    plVar9 = plVar9 + 8;
  } while( true );
}


=== FUN_14003a3b0 14003a3b0

void FUN_14003a3b0(undefined8 *param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  
  *param_1 = CDialogInsertBookmark::vftable;
  FUN_14012d8ac(param_1 + 0x91);
  param_1[0x73] = CDarkButton::vftable;
  FUN_140128d5c();
  param_1[0x56] = CDarkEdit::vftable;
  FUN_140128dac();
  param_1[0x39] = CDarkEdit::vftable;
  FUN_140128dac();
  plVar4 = (longlong *)param_1[0x37];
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
  FUN_140004cf0(param_1);
  return;
}


