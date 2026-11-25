=== FUN_1400c0360 1400c0360

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

ulonglong FUN_1400c0360(undefined8 param_1,ulonglong param_2,ulonglong param_3,uint param_4,
                       int param_5,int param_6,uint param_7,longlong param_8)

{
  int *piVar1;
  ulonglong uVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  undefined8 uVar6;
  HWND pHVar7;
  CWnd *pCVar8;
  uint uVar9;
  uint uVar10;
  bool bVar11;
  undefined1 auStack_6d8 [32];
  undefined4 local_6b8;
  undefined4 local_6b0;
  undefined8 *local_698;
  longlong local_690;
  longlong local_688;
  longlong local_680;
  uint local_678;
  longlong local_670;
  undefined8 local_668;
  undefined8 *local_660;
  undefined4 local_658;
  undefined8 local_654;
  undefined4 local_64c;
  undefined2 local_648;
  undefined8 local_646;
  undefined1 local_638 [480];
  undefined8 local_458;
  longlong local_450;
  char local_447;
  undefined8 local_444;
  undefined4 local_43c;
  undefined4 local_438;
  uint local_418;
  uint local_414;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_6d8;
  local_670 = param_8;
  uVar9 = param_4 & 0xf;
  local_678 = param_4 & 0xf0;
  param_4 = param_4 & 0xf00;
  local_668 = param_1;
  if (param_6 != 0) {
    if (param_8 == 0) {
      return 0xffffffffffffffff;
    }
    iVar3 = FUN_140169258(param_1,L"DontShowMeThisDialogAgain",param_8,0);
    if (iVar3 != 0) {
      return (ulonglong)param_7;
    }
  }
  uVar10 = 0;
  FUN_1402d2e00(local_638,0,0x5e8);
  plVar4 = (longlong *)FUN_140101490();
  if (plVar4 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  local_698 = (undefined8 *)(**(code **)(*plVar4 + 0x18))(plVar4);
  local_660 = local_698 + 3;
  lVar5 = FUN_1401297ac();
  uVar2 = *(ulonglong *)(lVar5 + 0x20);
  plVar4 = (longlong *)FUN_140101490();
  if (plVar4 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  local_680 = (**(code **)(*plVar4 + 0x18))(plVar4);
  local_680 = local_680 + 0x18;
  if (uVar2 == 0) {
    lVar5 = 0;
LAB_1400c04a0:
    FUN_140005a10(&local_680,uVar2,lVar5);
  }
  else {
    if (0xffff < uVar2) {
      lVar5 = -1;
      do {
        lVar5 = lVar5 + 1;
      } while (*(short *)(uVar2 + lVar5 * 2) != 0);
      goto LAB_1400c04a0;
    }
    FUN_140005890(&local_680,uVar2 & 0xffff);
  }
  plVar4 = (longlong *)FUN_140101490();
  if (plVar4 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  local_688 = (**(code **)(*plVar4 + 0x18))(plVar4);
  local_688 = local_688 + 0x18;
  if (param_3 == 0) {
    lVar5 = 0;
LAB_1400c0500:
    FUN_140005a10(&local_688,param_3,lVar5);
  }
  else {
    if (0xffff < param_3) {
      lVar5 = -1;
      do {
        lVar5 = lVar5 + 1;
      } while (*(short *)(param_3 + lVar5 * 2) != 0);
      goto LAB_1400c0500;
    }
    FUN_140005890(&local_688,param_3 & 0xffff);
  }
  plVar4 = (longlong *)FUN_140101490();
  if (plVar4 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  local_690 = (**(code **)(*plVar4 + 0x18))(plVar4);
  local_690 = local_690 + 0x18;
  if (param_2 == 0) {
    lVar5 = 0;
LAB_1400c0560:
    FUN_140005a10(&local_690,param_2,lVar5);
  }
  else {
    if (0xffff < param_2) {
      lVar5 = -1;
      do {
        lVar5 = lVar5 + 1;
      } while (*(short *)(param_2 + lVar5 * 2) != 0);
      goto LAB_1400c0560;
    }
    FUN_140005890(&local_690,param_2 & 0xffff);
  }
  local_6b0 = 0;
  local_6b8 = 1;
  FUN_1400a3290(local_638,&local_690,&local_688,&local_680);
  LOCK();
  piVar1 = (int *)(local_690 + -8);
  iVar3 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar3 < 2) {
    (**(code **)(**(longlong **)(local_690 + -0x18) + 8))();
  }
  LOCK();
  piVar1 = (int *)(local_688 + -8);
  iVar3 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar3 < 2) {
    (**(code **)(**(longlong **)(local_688 + -0x18) + 8))();
  }
  LOCK();
  piVar1 = (int *)(local_680 + -8);
  iVar3 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar3 < 2) {
    (**(code **)(**(longlong **)(local_680 + -0x18) + 8))();
  }
  LOCK();
  piVar1 = (int *)(local_698 + 2);
  iVar3 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar3 < 2) {
    (**(code **)(*(longlong *)*local_698 + 8))();
  }
  if (param_6 != 0) {
    plVar4 = (longlong *)FUN_1400c0ae0();
    lVar5 = *plVar4;
    plVar4 = (longlong *)(local_450 + -0x18);
    if ((longlong *)(lVar5 + -0x18) != plVar4) {
      if ((*(int *)(local_450 + -8) < 0) || (*(longlong *)(lVar5 + -0x18) != *plVar4)) {
        FUN_140005a10(&local_450,lVar5,*(undefined4 *)(lVar5 + -0x10));
      }
      else {
        lVar5 = FUN_140008cf0();
        LOCK();
        piVar1 = (int *)(local_450 + -8);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 < 2) {
          (**(code **)(*(longlong *)*plVar4 + 8))((longlong *)*plVar4,plVar4);
        }
        local_450 = lVar5 + 0x18;
      }
    }
    LOCK();
    piVar1 = (int *)(local_698 + -1);
    iVar3 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar3 < 2) {
      (**(code **)(*(longlong *)local_698[-3] + 8))();
    }
    local_447 = '\0';
  }
  local_43c = 0;
  if (param_5 == 0xf103) {
    local_444 = 0;
    uVar10 = 8;
    uVar6 = FUN_1400c0ae0();
    FUN_1400bc9f0(local_638,6,uVar6);
    LOCK();
    piVar1 = (int *)(local_698 + -1);
    iVar3 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar3 < 2) {
      (**(code **)(*(longlong *)local_698[-3] + 8))();
    }
    uVar6 = FUN_1400c0ae0();
    FUN_1400bc9f0(local_638,7,uVar6);
    LOCK();
    piVar1 = (int *)(local_698 + -1);
    iVar3 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar3 < 2) {
      (**(code **)(*(longlong *)local_698[-3] + 8))();
    }
    uVar6 = FUN_1400c0ae0();
    FUN_1400bc9f0(local_638,2,uVar6);
    LOCK();
    piVar1 = (int *)(local_698 + -1);
    iVar3 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar3 < 2) {
      (**(code **)(*(longlong *)local_698[-3] + 8))();
    }
    goto LAB_1400c09d2;
  }
  if (uVar9 == 1) {
    uVar10 = 8;
    local_444 = 9;
    if (param_4 == 0) {
      local_438 = 1;
    }
    else {
LAB_1400c0893:
      bVar11 = param_4 == 0x100;
LAB_1400c0899:
      uVar10 = 8;
      if (bVar11) {
        local_438 = 2;
      }
    }
  }
  else if (uVar9 == 2) {
    local_444 = 0x10;
    uVar6 = FUN_1400c0ae0(0,&local_698,3);
    FUN_1400bc9f0(local_638,3,uVar6);
    LOCK();
    piVar1 = (int *)(local_698 + -1);
    iVar3 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar3 < 2) {
      (**(code **)(*(longlong *)local_698[-3] + 8))();
    }
    uVar6 = FUN_1400c0ae0();
    FUN_1400bc9f0(local_638,5,uVar6);
    LOCK();
    piVar1 = (int *)(local_698 + -1);
    iVar3 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar3 < 2) {
      (**(code **)(*(longlong *)local_698[-3] + 8))();
    }
    if (param_4 == 0) {
      local_438 = 4;
    }
    else if (param_4 == 0x100) {
      local_438 = 3;
    }
    else if (param_4 == 0x200) {
      local_438 = 5;
    }
  }
  else if (uVar9 == 3) {
    uVar10 = 8;
    local_444 = 0xe;
    if (param_4 == 0) {
      local_438 = 6;
    }
    else {
      if (param_4 != 0x100) {
        bVar11 = param_4 == 0x200;
        goto LAB_1400c0899;
      }
      local_438 = 7;
    }
  }
  else if (uVar9 == 4) {
    local_444 = 6;
    if (param_4 == 0) {
      local_438 = 6;
    }
    else if (param_4 == 0x100) {
      local_438 = 7;
    }
  }
  else {
    uVar10 = 8;
    if (uVar9 == 5) {
      local_444 = 0x18;
      if (param_4 != 0) goto LAB_1400c0893;
      local_438 = 4;
    }
    else {
      local_444 = 1;
    }
  }
  if (local_678 == 0x10) {
    local_458 = 0xfffe;
  }
  else if (local_678 != 0x20) {
    if (local_678 != 0x30) {
      if (local_678 == 0x40) {
        local_458 = 0xfffd;
        goto LAB_1400c09d2;
      }
      if ((uVar9 != 0) && (uVar9 != 1)) goto LAB_1400c09d2;
    }
    local_458 = 0xffff;
  }
LAB_1400c09d2:
  local_418 = uVar10 | 0x1000;
  pHVar7 = GetActiveWindow();
  pCVar8 = CWnd::FromHandle(pHVar7);
  local_654 = 0;
  local_64c = 0x12c0000;
  local_646 = 0;
  local_658 = 0x80c00080;
  if ((local_418 & 8) != 0) {
    local_658 = 0x80c80080;
  }
  local_648 = 0x96;
  FUN_1400ffad4(local_638,&local_658,pCVar8);
  uVar9 = FUN_1400ff748(local_638);
  local_414 = uVar9;
  if ((param_6 != 0) && (local_447 != '\0')) {
    FUN_14016a620(local_668,L"DontShowMeThisDialogAgain",local_670,1);
  }
  if (uVar9 == 0) {
    uVar9 = local_414;
  }
  FUN_1400a3580(local_638);
  return (ulonglong)uVar9;
}


