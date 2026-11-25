=== FUN_1400eb9b0 1400eb9b0

CMFCVisualManagerOfficeXP * FUN_1400eb9b0(CMFCVisualManagerOfficeXP *param_1,uint param_2)

{
  *(undefined ***)param_1 = MargreteVisualManagerDarkMode::vftable;
  CMFCVisualManagerOfficeXP::~CMFCVisualManagerOfficeXP(param_1);
  if ((param_2 & 1) != 0) {
    if ((param_2 & 4) == 0) {
      FUN_1400f3180();
      return param_1;
    }
    _guard_check_icall(param_1,0x210);
  }
  return param_1;
}


=== FUN_1400ec250 1400ec250

void FUN_1400ec250(undefined8 param_1,undefined8 param_2,undefined8 param_3,undefined8 param_4)

{
  FUN_140144418(param_2,param_4,0x1f1f1f);
  return;
}


=== FUN_1400ebfb0 1400ebfb0

void FUN_1400ebfb0(longlong *param_1,undefined8 param_2,longlong param_3,undefined4 *param_4)

{
  int iVar1;
  undefined8 uVar2;
  undefined4 local_38;
  undefined4 uStack_34;
  undefined4 uStack_30;
  undefined4 uStack_2c;
  
  iVar1 = FUN_140133964(param_3,&PTR_s_CMFCStatusBar_140302c18);
  if (iVar1 == 0) {
    iVar1 = FUN_140133964(param_3,&PTR_s_CMFCRibbonStatusBar_140306180);
    if (iVar1 == 0) {
      if (*(int *)(param_3 + 0xf4) == 0) {
        iVar1 = FUN_140133964(param_3,&PTR_s_CMFCCaptionBar_1403061c8);
        if (iVar1 == 0) {
          iVar1 = FUN_140133964(param_3,&PTR_s_CMFCColorBar_1403f0a10);
          if (iVar1 == 0) {
            iVar1 = FUN_140133964(param_3,&PTR_s_CMFCPopupMenuBar_1403f0aa8);
            if (iVar1 == 0) {
              local_38 = *param_4;
              uStack_34 = param_4[1];
              uStack_30 = param_4[2];
              uStack_2c = param_4[3];
              (**(code **)(*param_1 + 0x38))(param_1,param_2,param_3,&local_38);
              return;
            }
            uVar2 = 0x2e2e2e;
            goto LAB_1400ec06d;
          }
        }
      }
      uVar2 = 0x1f1f1f;
      goto LAB_1400ec06d;
    }
  }
  uVar2 = 0x424242;
LAB_1400ec06d:
  FUN_140144418(param_2,param_4,uVar2);
  return;
}


=== FUN_1400ec270 1400ec270

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400ec270(longlong param_1,undefined8 param_2,CWnd *param_3,int *param_4)

{
  longlong *plVar1;
  int iVar2;
  longlong lVar3;
  int iVar4;
  int iVar5;
  undefined1 auStack_88 [32];
  tagRECT local_68;
  tagRECT local_58;
  tagRECT local_48;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_88;
  FUN_140144418(param_2,param_4,0x424242);
  if (DAT_1404024bc != 0) {
    return;
  }
  if (*(int *)(param_1 + 0x200) == 0) {
    return;
  }
  plVar1 = *(longlong **)(param_3 + 0x228);
  if (plVar1 == (longlong *)0x0) {
    return;
  }
  lVar3 = FUN_140178c14(param_3);
  if (lVar3 != 0) {
    return;
  }
  iVar2 = (**(code **)(*plVar1 + 0x1c8))(plVar1);
  if (iVar2 == 0) {
    return;
  }
  local_58.left = 0;
  local_58.top = 0;
  local_58.right = 0;
  local_58.bottom = 0;
  SetRectEmpty(&local_58);
  local_68._0_8_ = plVar1[0xd];
  local_68._8_8_ = plVar1[0xe];
  CWnd::ClientToScreen((CWnd *)plVar1[0x10],&local_68);
  CWnd::ScreenToClient(param_3,&local_68);
  iVar2 = *(int *)(param_3 + 0x1650);
  if (iVar2 == 1) {
    local_58.bottom = param_4[1];
    local_58.top = local_58.bottom + -1;
LAB_1400ec3c0:
    iVar5 = local_68.left + 1;
    iVar4 = local_68.right + -1;
    iVar2 = param_4[2] - *param_4;
    local_58.right = iVar4;
    local_58.left = iVar5;
  }
  else {
    if (iVar2 == 2) {
      local_58.top = param_4[3];
      local_58.bottom = local_58.top + 1;
      goto LAB_1400ec3c0;
    }
    if (iVar2 != 3) {
      if (iVar2 == 4) {
        local_58.left = param_4[2];
        local_58.bottom = local_68.bottom + -1;
        local_58.top = local_68.top + 1;
        local_58.right = local_58.left + 1;
        if ((param_4[3] - param_4[1]) + 2 < local_58.bottom - local_58.top) {
          return;
        }
      }
      goto LAB_1400ec3e6;
    }
    iVar5 = local_68.top + 1;
    iVar4 = local_68.bottom + -1;
    iVar2 = param_4[3] - param_4[1];
    local_58.right = *param_4;
    local_58.bottom = iVar4;
    local_58.left = *param_4 + -1;
    local_58.top = iVar5;
  }
  if (iVar2 + 2 < iVar4 - iVar5) {
    return;
  }
LAB_1400ec3e6:
  local_48.left = *param_4;
  local_48.top = param_4[1];
  local_48.right = param_4[2];
  local_48.bottom = param_4[3];
  InflateRect(&local_48,1,1);
  IntersectRect(&local_58,&local_58,&local_48);
  InflateRect(&local_68,1,1);
  IntersectRect(&local_58,&local_58,&local_68);
  local_58.bottom = local_58.bottom + DAT_1403f26d4;
  local_58.right = local_58.right + (1 - DAT_1403f26d4);
  local_58.top = local_58.top - DAT_1403f26d4;
  local_58.left = local_58.left + -1 + DAT_1403f26d4;
  FUN_140144418(param_2,&local_58,0x2e2e2e);
  return;
}


=== FUN_1400ebae0 1400ebae0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400ebae0(longlong *param_1,longlong *param_2,int *param_3,uint param_4,longlong param_5)

{
  int *piVar1;
  bool bVar2;
  longlong lVar3;
  longlong lVar4;
  bool bVar5;
  int iVar6;
  CFont *pCVar7;
  longlong *plVar8;
  longlong *plVar9;
  longlong lVar10;
  HBRUSH hbr;
  longlong *plVar11;
  undefined1 auStack_118 [32];
  undefined8 local_f8;
  undefined4 local_e8;
  undefined4 local_e4;
  longlong local_e0;
  undefined4 local_d8;
  undefined4 local_d4;
  longlong local_d0;
  undefined8 local_c8;
  longlong local_c0;
  tagRECT local_b8;
  int local_a8;
  int iStack_a4;
  int iStack_a0;
  int iStack_9c;
  tagTEXTMETRICW local_98;
  ulonglong local_58;
  
  local_58 = DAT_1403f19c0 ^ (ulonglong)auStack_118;
  local_e8 = 0;
  if ((param_5 != 0) && (*(int *)(param_5 + 0xf4) != 0)) {
    local_a8 = *param_3;
    iStack_a4 = param_3[1];
    iStack_a0 = param_3[2];
    iStack_9c = param_3[3];
    local_f8 = param_5;
    FUN_14013973c(local_a8,param_2,&local_a8);
    return;
  }
  if ((param_1 == (longlong *)0xfffffffffffffec0) || (param_1[0x29] == 0)) {
    (**(code **)(*param_1 + 0x610))();
  }
  if ((param_5 == 0) || (iVar6 = FUN_140133964(param_5,&PTR_s_CDockablePane_1403f06c0), iVar6 == 0))
  {
    bVar2 = false;
    bVar5 = false;
    if (param_5 == 0) goto LAB_1400ebb9a;
  }
  else {
    bVar5 = true;
  }
  bVar2 = bVar5;
  FUN_140133964(param_5,&PTR_s_CMFCMenuBar_1403f0900);
LAB_1400ebb9a:
  local_b8.left = *param_3;
  local_b8.top = param_3[1];
  local_b8.right = param_3[2];
  local_b8.bottom = param_3[3];
  if (bVar2) {
    InflateRect(&local_b8,-4,0);
    param_4 = (uint)(param_4 == 0);
  }
  else if (param_4 == 0) {
    local_b8.bottom = (local_b8.top + local_b8.bottom) / 2;
    local_b8.top = local_b8.bottom + -1;
    local_b8.bottom = local_b8.bottom + 2;
    InflateRect(&local_b8,-5,0);
  }
  else {
    local_b8.right = (local_b8.right + local_b8.left) / 2;
    local_b8.left = local_b8.right + -1;
    local_b8.right = local_b8.right + 2;
    InflateRect(&local_b8,0,-5);
  }
  local_d4 = (**(code **)(*param_2 + 0x60))(param_2,0x3d3d3d);
  local_e4 = (**(code **)(*param_2 + 0x58))(param_2,0x1f1f1f);
  lVar10 = 0x140;
  if (param_4 == 0) {
    lVar10 = 0x150;
  }
  if (lVar10 + (longlong)param_1 == 0) {
    hbr = (HBRUSH)0x0;
  }
  else {
    hbr = *(HBRUSH *)(lVar10 + (longlong)param_1 + 8);
  }
  FillRect((HDC)param_2[1],&local_b8,hbr);
  if (bVar2) {
    local_d8 = FUN_1400fd918(param_2,2);
    (**(code **)(*param_2 + 0x60))(param_2,0xd6d6d6);
    pCVar7 = CMFCMenuBar::GetMenuFont(param_4);
    local_c8 = (**(code **)(*param_2 + 0x50))(param_2,pCVar7);
    local_c0 = 0;
    plVar8 = (longlong *)FUN_140101490();
    if (plVar8 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
      FUN_140005e10(0x80004005);
    }
    local_c0 = (**(code **)(*plVar8 + 0x18))(plVar8);
    local_c0 = local_c0 + 0x18;
    FUN_1400f634c(param_5,&local_c0);
    local_d0 = 0;
    if ((*(longlong **)(local_c0 + -0x18) == (longlong *)0x0) ||
       (plVar8 = (longlong *)(**(code **)(**(longlong **)(local_c0 + -0x18) + 0x20))(),
       plVar8 == (longlong *)0x0)) {
      plVar8 = (longlong *)FUN_140101490();
      plVar8 = (longlong *)(**(code **)(*plVar8 + 0x20))(plVar8);
    }
    if (plVar8 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
      FUN_140005e10(0x80004005);
    }
    local_d0 = (**(code **)(*plVar8 + 0x18))();
    local_d0 = local_d0 + 0x18;
    local_e8 = 1;
    local_f8 = CONCAT44(local_f8._4_4_,*(undefined4 *)(local_c0 + -0x10));
    FUN_140008be0(&local_d0,&DAT_14034adf0,1);
    lVar10 = local_d0;
    local_e0 = 0;
    plVar8 = (longlong *)(local_d0 + -0x18);
    if (((longlong *)*plVar8 == (longlong *)0x0) ||
       (plVar9 = (longlong *)(**(code **)(*(longlong *)*plVar8 + 0x20))(), plVar9 == (longlong *)0x0
       )) {
      plVar9 = (longlong *)FUN_140101490();
      plVar9 = (longlong *)(**(code **)(*plVar9 + 0x20))(plVar9);
    }
    if (plVar9 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
      FUN_140005e10(0x80004005);
    }
    local_e0 = (**(code **)(*plVar9 + 0x18))();
    local_e0 = local_e0 + 0x18;
    local_e8 = 3;
    local_f8 = CONCAT44(local_f8._4_4_,1);
    FUN_140008be0(&local_e0,lVar10,*(undefined4 *)(lVar10 + -0x10),&DAT_14034adf0);
    lVar4 = local_c0;
    lVar3 = local_e0;
    plVar9 = (longlong *)(local_e0 + -0x18);
    plVar11 = (longlong *)(local_c0 + -0x18);
    if (plVar9 != plVar11) {
      if ((*(int *)(local_c0 + -8) < 0) || (*plVar9 != *plVar11)) {
        FUN_140005a10(&local_c0,local_e0,*(undefined4 *)(local_e0 + -0x10));
      }
      else {
        local_e0 = FUN_140008cf0(plVar9);
        LOCK();
        piVar1 = (int *)(lVar4 + -8);
        iVar6 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar6 < 2) {
          (**(code **)(*(longlong *)*plVar11 + 8))((longlong *)*plVar11,plVar11);
        }
        local_c0 = local_e0 + 0x18;
      }
    }
    LOCK();
    piVar1 = (int *)(lVar3 + -8);
    iVar6 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar6 < 2) {
      (**(code **)(*(longlong *)*plVar9 + 8))((longlong *)*plVar9,plVar9);
    }
    LOCK();
    piVar1 = (int *)(lVar10 + -8);
    iVar6 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar6 < 2) {
      (**(code **)(*(longlong *)*plVar8 + 8))((longlong *)*plVar8,plVar8);
    }
    local_a8 = *param_3;
    iStack_a4 = param_3[1];
    iStack_a0 = param_3[2];
    iStack_9c = param_3[3];
    GetTextMetricsW((HDC)param_2[2],&local_98);
    if (param_4 == 0) {
      local_a8 = iStack_a0 - (((param_3[2] - *param_3) - local_98.tmHeight) + 1) / 2;
      iStack_a4 = param_3[1];
      local_f8 = CONCAT44(local_f8._4_4_,0x100);
      iStack_9c = iStack_a4;
      (**(code **)(*param_2 + 0xd0))(param_2,local_c0,*(undefined4 *)(local_c0 + -0x10),&local_a8);
    }
    else {
      iStack_a4 = iStack_a4 + (((param_3[3] - param_3[1]) - local_98.tmHeight) + -1) / 2;
      local_f8 = (ulonglong)local_f8._4_4_ << 0x20;
      (**(code **)(*param_2 + 0xd0))(param_2,local_c0,*(undefined4 *)(local_c0 + -0x10));
    }
    (**(code **)(*param_2 + 0x50))(param_2,local_c8);
    FUN_1400fd918(param_2,local_d8);
    LOCK();
    piVar1 = (int *)(local_c0 + -8);
    iVar6 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar6 < 2) {
      (**(code **)(**(longlong **)(local_c0 + -0x18) + 8))();
    }
  }
  (**(code **)(*param_2 + 0x60))(param_2,local_d4);
  (**(code **)(*param_2 + 0x58))(param_2,local_e4);
  return;
}


=== FUN_1400ec090 1400ec090

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1400ec090(undefined8 param_1,undefined8 param_2,longlong param_3,int *param_4,int param_5)

{
  int iVar1;
  longlong *plVar2;
  int *piVar3;
  longlong lVar4;
  int iVar5;
  undefined1 auStack_58 [32];
  undefined1 local_38 [8];
  tagRECT local_30;
  ulonglong local_20;
  
  local_20 = DAT_1403f19c0 ^ (ulonglong)auStack_58;
  plVar2 = (longlong *)FUN_1401338c4(&PTR_s_CMFCPopupMenuBar_1403f0aa8,param_3);
  iVar1 = DAT_1403f26d4;
  if (plVar2 == (longlong *)0x0) {
    if (param_5 != 0) {
      iVar5 = (param_4[2] + *param_4) / 2;
      iVar1 = DAT_1403f26d4 + -1;
      *param_4 = iVar5 - (DAT_1403f26d4 + 1) / 2;
      param_4[2] = iVar1 + iVar5;
      goto LAB_1400ec1ee;
    }
    iVar5 = (param_4[3] + param_4[1]) / 2;
    param_4[1] = iVar5 - (DAT_1403f26d4 + 1) / 2;
  }
  else {
    local_30.left = 0;
    local_30.top = 0;
    local_30.right = 0;
    local_30.bottom = 0;
    GetClientRect(*(HWND *)(param_3 + 0x40),&local_30);
    if ((int)plVar2[0x217] == 0) {
      iVar5 = (int)_DAT_1403f0528;
      if (*(int *)((longlong)plVar2 + 0x10bc) != 0) {
        iVar5 = (int)DAT_1403f0548;
      }
    }
    else {
      lVar4 = 0x1168;
      if (*(int *)((longlong)plVar2 + 0x10bc) == 0) {
        lVar4 = 0x1158;
      }
      iVar5 = (int)*(undefined8 *)(lVar4 + (longlong)plVar2);
    }
    iVar1 = (**(code **)(*plVar2 + 0x6b8))(plVar2);
    if (iVar1 != 0) {
      plVar2 = (longlong *)FUN_140099e90();
      piVar3 = (int *)(**(code **)(*plVar2 + 0x280))(plVar2,local_38);
      iVar5 = iVar5 + *piVar3;
    }
    iVar1 = DAT_1403f26d4;
    *param_4 = local_30.left + iVar5;
    param_4[2] = local_30.right + iVar1 * -2;
    iVar5 = (param_4[3] + param_4[1]) / 2;
    param_4[1] = iVar5 - (iVar1 + 1) / 2;
  }
  param_4[3] = iVar1 + -1 + iVar5;
LAB_1400ec1ee:
  FUN_140144418(param_2,param_4,0x3d3d3d);
  return;
}


=== FUN_1400eca70 1400eca70

undefined8
FUN_1400eca70(undefined8 param_1,undefined8 param_2,undefined8 param_3,int param_4,
             undefined4 *param_5)

{
  undefined8 uVar1;
  undefined4 local_18;
  int local_14;
  undefined4 local_10;
  int local_c;
  
  FUN_140144418(param_2,param_5,0x1f1f1f);
  if (param_4 != 0) {
    local_14 = param_5[1];
    local_18 = *param_5;
    local_10 = param_5[2];
    local_c = local_14 + DAT_1403f26d4 * 2;
    FUN_140144418(param_2,&local_18,0xe86071);
  }
  uVar1 = 0xb2b2b2;
  if (param_4 != 0) {
    uVar1 = 0xfafafa;
  }
  return uVar1;
}


=== FUN_1400eccb0 1400eccb0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400eccb0(undefined8 param_1,CDC *param_2,longlong *param_3,undefined8 param_4,
                  undefined4 param_5,undefined4 param_6,int param_7,IMAGES_IDS param_8)

{
  IMAGE_STATE IVar1;
  undefined1 auStackY_68 [32];
  undefined8 local_38;
  int local_30;
  int local_2c;
  int local_28;
  int local_24;
  int local_20;
  int local_1c;
  int local_18;
  int local_14;
  ulonglong local_10;
  
  local_10 = DAT_1403f19c0 ^ (ulonglong)auStackY_68;
  if (param_3 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
    FUN_140101110();
  }
  (**(code **)(*param_3 + 0x18))(param_3,&local_20);
  if (((((int)param_3[1] != 0) || (*(int *)((longlong)param_3 + 0xc) != 0)) ||
      ((int)param_3[3] != 0)) && (param_7 == 0)) {
    FUN_140144418(param_2,&local_20,0xfafafa);
  }
  if ((param_8 != 0xffffffff) ||
     (param_8 = (**(code **)(*param_3 + 0x28))(param_3,param_5,param_6), param_8 != 0xffffffff)) {
    FUN_1401466fc(&local_30);
    local_28 = ((local_18 - local_30) - local_20) / 2 + local_20;
    local_24 = ((local_14 - local_2c) - local_1c) / 2 + local_1c;
    IVar1 = 0;
    if ((param_7 == 0) &&
       (((*(int *)((longlong)param_3 + 0xc) != 0 || ((int)param_3[1] != 0)) ||
        (IVar1 = 3, (int)param_3[3] != 0)))) {
      IVar1 = 1;
    }
    local_38 = 0;
    CMenuImages::Draw(param_2,param_8,(CPoint *)&local_28,IVar1,(CSize *)&local_38);
  }
  return;
}


=== FUN_1400ec220 1400ec220

undefined8 FUN_1400ec220(undefined8 param_1,undefined8 param_2,longlong param_3)

{
  undefined8 uVar1;
  
  if (param_3 == 0) {
                    /* WARNING: Subroutine does not return */
    FUN_140101110();
  }
  uVar1 = 0xd6d6d6;
  if ((*(uint *)(param_3 + 0x14) & 0x4000000) != 0) {
    uVar1 = 0x5c5c5c;
  }
  return uVar1;
}


=== FUN_1400eba10 1400eba10

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400eba10(undefined8 param_1,undefined8 param_2,undefined8 param_3,longlong param_4)

{
  int iVar1;
  int iVar2;
  int iVar3;
  ulonglong uVar4;
  int iVar5;
  int iVar6;
  undefined1 auStack_68 [32];
  int local_48;
  int local_44;
  int local_40;
  int local_3c;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  iVar1 = *(int *)(param_4 + 8);
  iVar5 = *(int *)(param_4 + 0xc) + DAT_1403f26d4 * -2;
  iVar3 = 0;
  iVar6 = 0;
  local_44 = DAT_1403f26d4;
  do {
    iVar2 = iVar1 + local_44 * -2;
    if (0 < (int)(iVar6 + 4U)) {
      uVar4 = (ulonglong)(iVar6 + 4U);
      do {
        local_48 = iVar2 - local_44;
        local_44 = iVar5 - local_44;
        local_40 = iVar2;
        local_3c = iVar5;
        FUN_140144418(param_2,&local_48,0xd6d6d6);
        iVar2 = iVar2 + DAT_1403f26d4 * -2;
        uVar4 = uVar4 - 1;
        local_44 = DAT_1403f26d4;
      } while (uVar4 != 0);
    }
    iVar3 = iVar3 + 1;
    iVar5 = iVar5 + local_44 * -2;
    iVar6 = iVar6 + -1;
  } while (iVar3 < 4);
  return;
}


=== FUN_1400ec800 1400ec800

void FUN_1400ec800(undefined8 param_1,longlong *param_2,RECT *param_3,int param_4,int param_5,
                  int param_6)

{
  COLORREF CVar1;
  HBRUSH pHVar2;
  undefined8 uVar3;
  undefined8 local_28 [2];
  
  uVar3 = 0x383838;
  if (param_5 != 0) {
    uVar3 = 0x1f1f1f;
  }
  FUN_140144418(param_2,param_3,uVar3);
  if (DAT_1403f2cd8 == (HBRUSH)0x0) {
    pHVar2 = CreateSolidBrush(0x424242);
    Attach(&PTR_vftable_1403f2cd0,pHVar2);
  }
  FrameRect((HDC)param_2[1],param_3,DAT_1403f2cd8);
  CVar1 = GetTextColor((HDC)param_2[2]);
  uVar3 = 0;
  local_28[0] = 0;
  if (param_4 == 0) {
    if ((param_5 != 0) && (param_6 != 0)) {
      uVar3 = 3;
    }
  }
  else {
    uVar3 = 1;
  }
  FUN_140146204(param_2,0,param_3,uVar3,local_28);
  (**(code **)(*param_2 + 0x60))(param_2,CVar1);
  return;
}


=== FUN_1400ec8e0 1400ec8e0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400ec8e0(undefined8 param_1,longlong param_2,RECT *param_3)

{
  HBRUSH pHVar1;
  int iVar2;
  undefined1 auStack_48 [32];
  tagRECT local_28;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_48;
  local_28.left = param_3->left;
  local_28.top = param_3->top;
  local_28.right = param_3->right;
  local_28.bottom = param_3->bottom;
  iVar2 = 0;
  if (0 < DAT_1403f26d4) {
    do {
      if (DAT_1403f2cd8 == (HBRUSH)0x0) {
        pHVar1 = CreateSolidBrush(0x424242);
        Attach(&PTR_vftable_1403f2cd0,pHVar1);
      }
      FrameRect(*(HDC *)(param_2 + 8),param_3,DAT_1403f2cd8);
      InflateRect(&local_28,-1,-1);
      iVar2 = iVar2 + 1;
    } while (iVar2 < DAT_1403f26d4);
  }
  return;
}


=== FUN_1400ec550 1400ec550

void FUN_1400ec550(longlong *param_1,undefined8 param_2,longlong param_3,LPRECT param_4,int param_5)

{
  uint uVar1;
  bool bVar2;
  int iVar3;
  int iVar4;
  longlong *plVar5;
  undefined8 uVar6;
  
  bVar2 = false;
  plVar5 = (longlong *)FUN_1401338c4(&PTR_s_CMFCToolBarMenuButton_1403f09e0,param_3);
  if (plVar5 != (longlong *)0x0) {
    if (plVar5[0x10] != 0) {
      FUN_140133964(plVar5[0x10],&PTR_s_CMFCMenuBar_1403f0900);
    }
    if ((((plVar5[0x10] != 0) &&
         (iVar3 = FUN_140133964(plVar5[0x10],&PTR_s_CMFCPopupMenuBar_1403f0aa8), iVar3 != 0)) &&
        (bVar2 = true, param_5 != 2)) && (param_5 != 1)) {
      return;
    }
  }
  uVar1 = *(uint *)(param_3 + 0x28);
  iVar3 = -1;
  uVar6 = 0x707070;
  if ((uVar1 >> 0x12 & 1) == 0) {
    if (((uVar1 >> 0x11 & 1) == 0) || (param_5 != 2)) {
      if ((uVar1 >> 0x10 & 1) == 0) {
        iVar3 = -1;
        if (param_5 == 2) {
          iVar3 = 0x3d3d3d;
        }
      }
      else {
        iVar3 = 0x3d3d3d;
      }
    }
    else {
      iVar3 = 0x2e2e2e;
    }
  }
  if (((plVar5 == (longlong *)0x0) || (bVar2)) ||
     (iVar4 = (**(code **)(*plVar5 + 0xe0))(plVar5), iVar4 == 0)) {
    if (iVar3 == -1) {
      return;
    }
  }
  else {
    (**(code **)(*param_1 + 0x618))(param_1,plVar5,param_4);
    iVar3 = 0x2e2e2e;
    uVar6 = 0x424242;
  }
  FUN_140144418(param_2,param_4,uVar6);
  InflateRect(param_4,-DAT_1403f26d4,-DAT_1403f26d4);
  FUN_140144418(param_2,param_4,iVar3);
  return;
}


=== FUN_1400ec6b0 1400ec6b0

void FUN_1400ec6b0(undefined8 param_1,undefined8 param_2,undefined8 param_3,LPRECT param_4)

{
  FUN_140144418(param_2,param_4,0x707070);
  InflateRect(param_4,-DAT_1403f26d4,-DAT_1403f26d4);
  FUN_140144418(param_2,param_4,0x3d3d3d);
  return;
}


=== FUN_1400ec4a0 1400ec4a0

undefined8 FUN_1400ec4a0(undefined8 param_1,longlong param_2)

{
  undefined8 uVar1;
  
  uVar1 = 0xd6d6d6;
  if ((*(uint *)(param_2 + 0x28) & 0x40000) != 0) {
    uVar1 = 0x5c5c5c;
  }
  return uVar1;
}


=== FUN_1400ec480 1400ec480

undefined8 FUN_1400ec480(undefined8 param_1,undefined8 param_2,int param_3,int param_4)

{
  undefined8 uVar1;
  
  uVar1 = 0xfafafa;
  if (param_3 == 0) {
    uVar1 = 0xd6d6d6;
  }
  if (param_4 != 0) {
    uVar1 = 0x5c5c5c;
  }
  return uVar1;
}


=== FUN_1400ec710 1400ec710

void FUN_1400ec710(void)

{
  CMFCVisualManager::OnDrawMenuCheck();
  return;
}


=== FUN_1400ed760 1400ed760

void FUN_1400ed760(longlong *param_1)

{
  (**(code **)(*param_1 + 0x108))();
  return;
}


=== FUN_1400ec4c0 1400ec4c0

undefined8 FUN_1400ec4c0(undefined8 param_1,longlong *param_2,int param_3)

{
  bool bVar1;
  int iVar2;
  undefined8 uVar3;
  
  if (DAT_1404024bc == 0) {
LAB_1400ec520:
    if ((*(uint *)(param_2 + 5) & 0x40000) != 0) {
      bVar1 = true;
      goto LAB_1400ec4f8;
    }
  }
  else {
    iVar2 = (**(code **)(*param_2 + 0xc0))();
    if (iVar2 == 0) {
      bVar1 = true;
      goto LAB_1400ec4f8;
    }
    if (DAT_1404024bc == 0) goto LAB_1400ec520;
  }
  bVar1 = false;
LAB_1400ec4f8:
  if ((param_3 == 2) && ((*(uint *)(param_2 + 5) & 0x30000) != 0)) {
    return 0xfafafa;
  }
  uVar3 = 0xd6d6d6;
  if (bVar1) {
    uVar3 = 0x5c5c5c;
  }
  return uVar3;
}


=== FUN_1400ed750 1400ed750

undefined4 FUN_1400ed750(longlong param_1)

{
  return *(undefined4 *)(param_1 + 0x118);
}


=== FUN_1400ec740 1400ec740

void FUN_1400ec740(undefined8 param_1,undefined8 param_2,undefined8 param_3)

{
  FUN_140144418(param_2,param_3,0x1f1f1f);
  return;
}


=== FUN_1400ec760 1400ec760

void FUN_1400ec760(longlong *param_1,undefined8 param_2,undefined4 *param_3,undefined4 param_4,
                  int param_5,longlong *param_6)

{
  undefined4 uVar1;
  undefined4 local_48;
  undefined4 uStack_44;
  undefined4 uStack_40;
  undefined4 uStack_3c;
  
  (**(code **)(*param_6 + 0x3b8))(param_6,param_4);
  if (param_5 != 0) {
    FUN_140144418(param_2,param_3,0x424242);
  }
  local_48 = *param_3;
  uStack_44 = param_3[1];
  uStack_40 = param_3[2];
  uStack_3c = param_3[3];
  uVar1 = 0xb2b2b2;
  if (param_5 != 0) {
    uVar1 = 0xfafafa;
  }
  (**(code **)(*param_1 + 0x1f8))(param_1,param_2,&local_48,param_4,param_5,param_6,uVar1);
  return;
}


=== FUN_1400ecb00 1400ecb00

void FUN_1400ecb00(undefined8 param_1,undefined8 param_2,undefined4 *param_3,undefined4 *param_4,
                  undefined4 *param_5,undefined4 *param_6,undefined4 *param_7,undefined4 *param_8,
                  undefined8 *param_9,undefined8 *param_10)

{
  HBRUSH pHVar1;
  
  *param_3 = 0x424242;
  *param_4 = 0x424242;
  *param_5 = 0x424242;
  *param_6 = 0x1f1f1f;
  *param_7 = 0x424242;
  *param_8 = 0x424242;
  if (DAT_1403f2ce8 == 0) {
    pHVar1 = CreateSolidBrush(0x1f1f1f);
    Attach(&PTR_vftable_1403f2ce0,pHVar1);
  }
  *param_9 = &PTR_vftable_1403f2ce0;
  if (DAT_1403f2cd8 == 0) {
    pHVar1 = CreateSolidBrush(0x424242);
    Attach(&PTR_vftable_1403f2cd0,pHVar1);
    *param_10 = &PTR_vftable_1403f2cd0;
    return;
  }
  *param_10 = &PTR_vftable_1403f2cd0;
  return;
}


=== FUN_1400eb8f0 1400eb8f0

int * FUN_1400eb8f0(undefined8 param_1,int *param_2)

{
  int iVar1;
  
  iVar1 = DAT_1403f26d4 * 2;
  *param_2 = iVar1;
  param_2[1] = iVar1;
  return param_2;
}


=== FUN_1400ece10 1400ece10

undefined8
FUN_1400ece10(undefined8 param_1,undefined8 param_2,undefined8 param_3,longlong *param_4,int param_5
             )

{
  undefined8 uVar1;
  longlong lVar2;
  int iVar3;
  
  FUN_140133964(param_4,&PTR_s_CMFCTasksPaneFrameWnd_1403f0ae0);
  uVar1 = (**(code **)(*param_4 + 0x350))(param_4);
  lVar2 = FUN_1401338c4(&PTR_s_CMFCBaseToolBar_140305400,uVar1);
  iVar3 = 0;
  if (lVar2 == 0) {
    iVar3 = param_5;
  }
  FUN_140144418(param_2,param_3,0x1f1f1f);
  uVar1 = 0xb2b2b2;
  if (iVar3 != 0) {
    uVar1 = 0xfafafa;
  }
  return uVar1;
}


=== FUN_1400ece80 1400ece80

void FUN_1400ece80(undefined8 param_1,longlong param_2,longlong param_3,RECT *param_4,int *param_5)

{
  int iVar1;
  int iVar2;
  HBRUSH pHVar3;
  int iVar4;
  
  iVar4 = 0;
  iVar1 = *param_5;
  iVar2 = iVar1 - param_4->left;
  if (*(int *)(param_3 + 0xec) == 0) {
    if (0 < iVar2) {
      do {
        if (DAT_1403f2cd8 == (HBRUSH)0x0) {
          pHVar3 = CreateSolidBrush(0x424242);
          Attach(&PTR_vftable_1403f2cd0,pHVar3);
        }
        FrameRect(*(HDC *)(param_2 + 8),param_4,DAT_1403f2cd8);
        InflateRect(param_4,-1,-1);
        iVar4 = iVar4 + 1;
      } while (iVar4 < iVar1 - param_4->left);
    }
  }
  else if (0 < iVar2) {
    do {
      if (DAT_1403f2d98 == (HBRUSH)0x0) {
        pHVar3 = CreateSolidBrush(0xe86071);
        Attach(&PTR_vftable_1403f2d90,pHVar3);
      }
      FrameRect(*(HDC *)(param_2 + 8),param_4,DAT_1403f2d98);
      InflateRect(param_4,-1,-1);
      iVar4 = iVar4 + 1;
    } while (iVar4 < iVar1 - param_4->left);
    return;
  }
  return;
}


=== FUN_1400ecf90 1400ecf90

void FUN_1400ecf90(undefined8 param_1,longlong param_2,undefined8 param_3,RECT *param_4,int *param_5
                  )

{
  int iVar1;
  HBRUSH pHVar2;
  int iVar3;
  
  iVar3 = 0;
  iVar1 = *param_5;
  if (0 < iVar1 - param_4->left) {
    do {
      if (DAT_1403f2cd8 == (HBRUSH)0x0) {
        pHVar2 = CreateSolidBrush(0x424242);
        Attach(&PTR_vftable_1403f2cd0,pHVar2);
      }
      FrameRect(*(HDC *)(param_2 + 8),param_4,DAT_1403f2cd8);
      InflateRect(param_4,-1,-1);
      iVar3 = iVar3 + 1;
    } while (iVar3 < iVar1 - param_4->left);
  }
  return;
}


=== FUN_1400ed020 1400ed020

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400ed020(undefined8 param_1,CDC *param_2,RECT *param_3,int param_4)

{
  int iVar1;
  int iVar2;
  int iVar3;
  CPen *pCVar4;
  undefined1 auStack_78 [32];
  undefined1 local_58 [8];
  undefined **local_50;
  undefined8 uStack_48;
  undefined **local_40;
  HBRUSH pHStack_38;
  ulonglong local_30;
  
  local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_78;
  local_40 = (undefined **)0x0;
  pHStack_38 = (HBRUSH)0x0;
  FUN_1400fc180(&local_40,0xd6d6d6);
  FrameRect(*(HDC *)(param_2 + 8),param_3,pHStack_38);
  InflateRect(param_3,DAT_1403f26d4 * -2,DAT_1403f26d4 * -2);
  local_50 = (undefined **)0x0;
  uStack_48 = 0;
  FUN_1400fc294(&local_50,0,1,0xd6d6d6);
  pCVar4 = CDC::SelectObject(param_2,(CPen *)&local_50);
  iVar1 = param_3->top;
  iVar2 = param_3->bottom;
  iVar3 = (param_3->right + param_3->left) / 2;
  CDC::MoveTo(param_2,(int)local_58,param_3->left);
  CDC::LineTo(param_2,param_3->right,(iVar1 + iVar2) / 2);
  if (param_4 == 0) {
    CDC::MoveTo(param_2,(int)local_58,iVar3);
    CDC::LineTo(param_2,iVar3,param_3->bottom);
  }
  CDC::SelectObject(param_2,pCVar4);
  local_50 = CPen::vftable;
  FUN_140006010(&local_50);
  local_40 = CBrush::vftable;
  FUN_140006010(&local_40);
  return;
}


=== FUN_1400ec9a0 1400ec9a0

void FUN_1400ec9a0(undefined8 param_1,longlong param_2,undefined8 param_3,RECT *param_4)

{
  HBRUSH pHVar1;
  
  if (DAT_1403f2cd8 == (HBRUSH)0x0) {
    pHVar1 = CreateSolidBrush(0x424242);
    Attach(&PTR_vftable_1403f2cd0,pHVar1);
  }
  FrameRect(*(HDC *)(param_2 + 8),param_4,DAT_1403f2cd8);
  InflateRect(param_4,-1,-1);
  if (DAT_1403f2cd8 == (HBRUSH)0x0) {
    pHVar1 = CreateSolidBrush(0x424242);
    Attach(&PTR_vftable_1403f2cd0,pHVar1);
  }
  FrameRect(*(HDC *)(param_2 + 8),param_4,DAT_1403f2cd8);
  return;
}


=== FUN_1400eca40 1400eca40

void FUN_1400eca40(undefined8 param_1,undefined8 param_2,undefined8 param_3,undefined8 param_4)

{
  FUN_140144418(param_2,param_4,0x1f1f1f);
  return;
}


=== FUN_1400eca60 1400eca60

undefined8 FUN_1400eca60(void)

{
  return 0xd6d6d6;
}


=== FUN_1400ecbc0 1400ecbc0

undefined8 FUN_1400ecbc0(undefined8 param_1,longlong param_2,RECT *param_3)

{
  HBRUSH pHVar1;
  
  FUN_140144418(param_2,param_3,0x1f1f1f);
  if (DAT_1403f2cd8 == (HBRUSH)0x0) {
    pHVar1 = CreateSolidBrush(0x424242);
    Attach(&PTR_vftable_1403f2cd0,pHVar1);
  }
  FrameRect(*(HDC *)(param_2 + 8),param_3,DAT_1403f2cd8);
  return 1;
}


=== FUN_1400ecc30 1400ecc30

undefined8
FUN_1400ecc30(undefined8 param_1,undefined8 param_2,undefined8 param_3,int param_4,int param_5,
             int param_6)

{
  undefined8 uVar1;
  undefined8 local_28 [2];
  
  if (param_6 == 0) {
    uVar1 = 0x1f1f1f;
    if (param_5 != 0) {
      uVar1 = 0x2e2e2e;
    }
  }
  else {
    uVar1 = 0x3d3d3d;
  }
  FUN_140144418(param_2,param_3,uVar1);
  local_28[0] = 0;
  FUN_140146204(param_2,0xd,param_3,param_4 != 0,local_28);
  return 1;
}


=== FUN_1400ed730 1400ed730

undefined8 FUN_1400ed730(longlong *param_1,int param_2)

{
  undefined8 uVar1;
  
  if (param_2 == 0) {
    return 0xffffffff;
  }
                    /* WARNING: Could not recover jumptable at 0x0001400ed737. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  uVar1 = (**(code **)(*param_1 + 0x188))();
  return uVar1;
}


=== FUN_1400ed720 1400ed720

undefined4 FUN_1400ed720(longlong param_1)

{
  return *(undefined4 *)(param_1 + 0xf4);
}


=== FUN_1400ed700 1400ed700

undefined4 * FUN_1400ed700(undefined8 param_1,undefined4 *param_2)

{
  *param_2 = 2;
  *(undefined8 *)(param_2 + 1) = 1;
  param_2[3] = 2;
  return param_2;
}


=== FUN_1400ed6f0 1400ed6f0

undefined4 FUN_1400ed6f0(longlong param_1)

{
  return *(undefined4 *)(param_1 + 0xc0);
}


=== FUN_1400eb910 1400eb910

undefined4 FUN_1400eb910(void)

{
  return DAT_1403f26d4;
}


