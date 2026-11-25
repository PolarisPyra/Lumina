=== thunk_FUN_1400ffd50 14003e2d0

void thunk_FUN_1400ffd50(undefined8 param_1)

{
  int iVar1;
  
  iVar1 = FUN_1400f9b18(param_1,1);
  if (iVar1 != 0) {
    FUN_1400ff99c(param_1,1);
  }
  return;
}


=== DoDataExchange 14003d790

/* Library Function - Multiple Matches With Same Base Name
    protected: virtual void __cdecl CMFCColorDialog::DoDataExchange(class CDataExchange * __ptr64)
   __ptr64
    protected: virtual void __cdecl CMFCToolBarsCommandsPropertyPage::DoDataExchange(class
   CDataExchange * __ptr64) __ptr64
   
   Library: Visual Studio 2015 Release */

void DoDataExchange(longlong param_1,undefined8 param_2)

{
  FUN_140102178(param_2,0x3f6,param_1 + 0x340);
  FUN_140102178(param_2,0x432,param_1 + 0x530);
  FUN_140102178(param_2,0x431,param_1 + 0x618);
  return;
}


=== FUN_140094560 140094560

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 * FUN_140094560(undefined8 *param_1,int *param_2)

{
  longlong *plVar1;
  CWnd *pCVar2;
  int iVar3;
  longlong lVar4;
  undefined8 *puVar5;
  int *piVar6;
  undefined1 auStack_78 [32];
  CWnd *local_58;
  longlong *local_50;
  CWnd *local_40;
  int *local_38;
  ulonglong local_30;
  
  local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_78;
  if (param_2 == (int *)0x0) {
    *param_1 = 0;
    param_1[1] = 0;
  }
  else {
    iVar3 = *param_2;
    local_38 = param_2;
    if (iVar3 == 0) {
      piVar6 = (int *)FUN_1400f3188(0x2d8);
      if (piVar6 == (int *)0x0) {
        piVar6 = (int *)0x0;
      }
      else {
        piVar6[0] = 0;
        piVar6[1] = 0;
        piVar6[2] = 0;
        piVar6[3] = 0;
        piVar6[2] = 1;
        piVar6[3] = 1;
        *(undefined ***)piVar6 = std::_Ref_count_obj2<UITrack>::vftable;
        local_38 = piVar6 + 4;
        *(undefined ***)local_38 = UITrack::vftable;
        piVar6[6] = 0;
        piVar6[7] = 0;
        pCVar2 = (CWnd *)(piVar6 + 8);
        local_58 = pCVar2;
        local_40 = (CWnd *)piVar6;
        CWnd::CWnd(pCVar2);
        *(undefined ***)pCVar2 = CDarkStatic::vftable;
        pCVar2 = (CWnd *)(piVar6 + 0x42);
        local_58 = pCVar2;
        CWnd::CWnd(pCVar2);
        *(undefined ***)pCVar2 = CDarkSliderCtrl::vftable;
        pCVar2 = (CWnd *)(piVar6 + 0x7c);
        local_58 = pCVar2;
        CWnd::CWnd(pCVar2);
        *(undefined ***)pCVar2 = CDarkStatic::vftable;
        *(int **)(piVar6 + 6) = param_2;
      }
      param_1[1] = piVar6;
    }
    else {
      if (iVar3 != 2) {
        if (iVar3 != 3) {
          *param_1 = 0;
          param_1[1] = 0;
          return param_1;
        }
        puVar5 = (undefined8 *)FUN_1400951c0(&local_58,&local_38);
        *param_1 = 0;
        param_1[1] = 0;
        *param_1 = *puVar5;
        param_1[1] = puVar5[1];
        *puVar5 = 0;
        puVar5[1] = 0;
        if (local_50 == (longlong *)0x0) {
          return param_1;
        }
        LOCK();
        plVar1 = local_50 + 1;
        lVar4 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar4 != 1) {
          return param_1;
        }
        (**(code **)*local_50)(local_50);
        LOCK();
        piVar6 = (int *)((longlong)local_50 + 0xc);
        iVar3 = *piVar6;
        *piVar6 = *piVar6 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*local_50 + 8))(local_50);
          return param_1;
        }
        return param_1;
      }
      piVar6 = (int *)FUN_1400f3188(0x110);
      if (piVar6 == (int *)0x0) {
        piVar6 = (int *)0x0;
      }
      else {
        piVar6[0] = 0;
        piVar6[1] = 0;
        piVar6[2] = 0;
        piVar6[3] = 0;
        piVar6[2] = 1;
        piVar6[3] = 1;
        *(undefined ***)piVar6 = std::_Ref_count_obj2<UICheck>::vftable;
        *(undefined ***)(piVar6 + 4) = UICheck::vftable;
        piVar6[6] = 0;
        piVar6[7] = 0;
        pCVar2 = (CWnd *)(piVar6 + 8);
        local_40 = pCVar2;
        local_38 = piVar6;
        CWnd::CWnd(pCVar2);
        *(undefined ***)pCVar2 = CDarkButton::vftable;
        piVar6[0x42] = 0;
        *(undefined2 *)(piVar6 + 0x43) = 0x101;
        *(int **)(piVar6 + 6) = param_2;
      }
      param_1[1] = piVar6;
    }
    *param_1 = piVar6 + 4;
  }
  return param_1;
}


