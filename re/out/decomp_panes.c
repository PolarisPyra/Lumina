=== FUN_1400af090 1400af090

void FUN_1400af090(ulonglong *param_1,ulonglong *param_2,ulonglong *param_3)

{
  ulonglong uVar1;
  longlong lVar2;
  ulonglong *puVar3;
  ulonglong *puVar4;
  
  lVar2 = (longlong)param_3 - (longlong)param_1 >> 4;
  if (lVar2 < 0x29) {
    uVar1 = *param_2;
    if (uVar1 < *param_1) {
      *param_2 = *param_1;
      *param_1 = uVar1;
      uVar1 = param_2[1];
      param_2[1] = param_1[1];
      param_1[1] = uVar1;
    }
    uVar1 = *param_3;
    if (uVar1 < *param_2) {
      *param_3 = *param_2;
      *param_2 = uVar1;
      uVar1 = param_3[1];
      param_3[1] = param_2[1];
      param_2[1] = uVar1;
      uVar1 = *param_2;
      if (uVar1 < *param_1) {
        *param_2 = *param_1;
        *param_1 = uVar1;
        uVar1 = param_2[1];
        param_2[1] = param_1[1];
        param_1[1] = uVar1;
      }
    }
  }
  else {
    lVar2 = lVar2 + 1 >> 3;
    puVar4 = param_1 + lVar2 * 4;
    uVar1 = param_1[lVar2 * 2];
    if (uVar1 < *param_1) {
      param_1[lVar2 * 2] = *param_1;
      *param_1 = uVar1;
      uVar1 = param_1[lVar2 * 2 + 1];
      param_1[lVar2 * 2 + 1] = param_1[1];
      param_1[1] = uVar1;
    }
    uVar1 = *puVar4;
    if (uVar1 < param_1[lVar2 * 2]) {
      *puVar4 = param_1[lVar2 * 2];
      param_1[lVar2 * 2] = uVar1;
      uVar1 = puVar4[1];
      puVar4[1] = param_1[lVar2 * 2 + 1];
      param_1[lVar2 * 2 + 1] = uVar1;
      uVar1 = param_1[lVar2 * 2];
      if (uVar1 < *param_1) {
        param_1[lVar2 * 2] = *param_1;
        *param_1 = uVar1;
        uVar1 = param_1[lVar2 * 2 + 1];
        param_1[lVar2 * 2 + 1] = param_1[1];
        param_1[1] = uVar1;
      }
    }
    uVar1 = *param_2;
    puVar4 = param_2 + lVar2 * -2;
    if (uVar1 < *puVar4) {
      *param_2 = *puVar4;
      *puVar4 = uVar1;
      uVar1 = param_2[1];
      param_2[1] = puVar4[1];
      puVar4[1] = uVar1;
    }
    uVar1 = param_2[lVar2 * 2];
    if (uVar1 < *param_2) {
      param_2[lVar2 * 2] = *param_2;
      *param_2 = uVar1;
      uVar1 = param_2[lVar2 * 2 + 1];
      param_2[lVar2 * 2 + 1] = param_2[1];
      param_2[1] = uVar1;
      uVar1 = *param_2;
      if (uVar1 < *puVar4) {
        *param_2 = *puVar4;
        *puVar4 = uVar1;
        uVar1 = param_2[1];
        param_2[1] = puVar4[1];
        puVar4[1] = uVar1;
      }
    }
    puVar3 = param_3 + lVar2 * -2;
    puVar4 = param_3 + lVar2 * -4;
    uVar1 = *puVar3;
    if (uVar1 < *puVar4) {
      *puVar3 = *puVar4;
      *puVar4 = uVar1;
      uVar1 = puVar3[1];
      puVar3[1] = puVar4[1];
      puVar4[1] = uVar1;
    }
    uVar1 = *param_3;
    if (uVar1 < *puVar3) {
      *param_3 = *puVar3;
      *puVar3 = uVar1;
      uVar1 = param_3[1];
      param_3[1] = puVar3[1];
      puVar3[1] = uVar1;
      uVar1 = *puVar3;
      if (uVar1 < *puVar4) {
        *puVar3 = *puVar4;
        *puVar4 = uVar1;
        uVar1 = puVar3[1];
        puVar3[1] = puVar4[1];
        puVar4[1] = uVar1;
      }
    }
    uVar1 = *param_2;
    param_1 = param_1 + lVar2 * 2;
    if (uVar1 < *param_1) {
      *param_2 = *param_1;
      *param_1 = uVar1;
      uVar1 = param_2[1];
      param_2[1] = param_1[1];
      param_1[1] = uVar1;
    }
    uVar1 = *puVar3;
    if (uVar1 < *param_2) {
      *puVar3 = *param_2;
      *param_2 = uVar1;
      uVar1 = puVar3[1];
      puVar3[1] = param_2[1];
      param_2[1] = uVar1;
      uVar1 = *param_2;
      if (uVar1 < *param_1) {
        *param_2 = *param_1;
        *param_1 = uVar1;
        uVar1 = param_2[1];
        param_2[1] = param_1[1];
        param_1[1] = uVar1;
        return;
      }
    }
  }
  return;
}


=== FUN_1400af310 1400af310

undefined ** FUN_1400af310(void)

{
  return &PTR_s_CMgxcDocTemplate_14038f570;
}


=== FUN_1400af320 1400af320

undefined8 FUN_1400af320(undefined8 param_1,ulonglong param_2)

{
  FUN_140146f40();
  if ((param_2 & 1) != 0) {
    if ((param_2 & 4) == 0) {
      FUN_1400f3180();
      return param_1;
    }
    _guard_check_icall(param_1,0xf8);
  }
  return param_1;
}


=== FUN_1400af370 1400af370

void FUN_1400af370(undefined8 *param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  
  plVar4 = (longlong *)param_1[1];
  *param_1 = 0;
  param_1[1] = 0;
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
  *(undefined2 *)(param_1 + 2) = 0;
  *(undefined1 *)((longlong)param_1 + 0x12) = 0;
  *(undefined8 *)((longlong)param_1 + 0x14) = 0;
  return;
}


=== FUN_1400af3f0 1400af3f0

undefined ** FUN_1400af3f0(void)

{
  return &PTR_s_CPaneFrontView_140390210;
}


=== FUN_1400af400 1400af400

undefined8 FUN_1400af400(void)

{
  return 0x1403901a0;
}


=== FUN_1400af410 1400af410

CDockablePane * FUN_1400af410(CDockablePane *param_1,ulonglong param_2)

{
  *(undefined ***)param_1 = CPaneFrontView::vftable;
  FUN_1400afa20(param_1 + 0x4e0);
  CDockablePane::~CDockablePane(param_1);
  if ((param_2 & 1) != 0) {
    if ((param_2 & 4) == 0) {
      FUN_1400f3180();
      return param_1;
    }
    _guard_check_icall(param_1,0x8d0);
  }
  return param_1;
}


=== FUN_1400af480 1400af480

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400af480(longlong *param_1)

{
  int *piVar1;
  longlong *plVar2;
  longlong lVar3;
  int iVar4;
  longlong *plVar5;
  longlong lVar6;
  undefined1 auStack_58 [32];
  longlong local_38;
  longlong local_30;
  longlong local_28;
  longlong *plStack_20;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_58;
  param_1[0xb9] = 0;
  plVar5 = (longlong *)FUN_14010423c();
  if (plVar5 != (longlong *)0x0) {
    lVar6 = (**(code **)(*plVar5 + 0xe8))(plVar5);
    if (lVar6 != 0) {
      lVar6 = FUN_14014f27c(lVar6);
      if ((lVar6 != 0) && (lVar3 = *(longlong *)(lVar6 + 0xe8), lVar3 != 0)) {
        if (*(longlong *)(lVar6 + 0x100) != 0) {
          LOCK();
          piVar1 = (int *)(*(longlong *)(lVar6 + 0x100) + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        local_28 = *(longlong *)(lVar6 + 0xf8);
        plVar5 = *(longlong **)(lVar6 + 0x100);
        param_1[0xb9] = lVar3;
        *(undefined1 *)(param_1[0xba] + 0x30) = *(undefined1 *)(local_28 + 0x30);
        *(undefined4 *)(param_1[0xba] + 0x28) = *(undefined4 *)(local_28 + 0x28);
        if (param_1[0xbb] != 0) {
          LOCK();
          piVar1 = (int *)(param_1[0xbb] + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        local_38 = param_1[0xba];
        local_30 = param_1[0xbb];
        plStack_20 = plVar5;
        FUN_14000d210(param_1 + 0xbc,&local_38);
        iVar4 = (**(code **)(*param_1 + 0x2f8))(param_1);
        if (iVar4 != 0) {
          (**(code **)(param_1[0x9c] + 0x2d0))();
        }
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
            iVar4 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar4 == 1) {
              (**(code **)(*plVar5 + 8))(plVar5);
            }
          }
        }
      }
    }
  }
  return;
}


=== FUN_1400af5f0 1400af5f0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400af5f0(longlong param_1)

{
  undefined8 uVar1;
  undefined1 auStack_58 [32];
  undefined4 local_38;
  undefined8 local_30;
  tagRECT local_28;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_58;
  uVar1 = FUN_14014aeb4();
  if ((int)uVar1 == -1) {
    return uVar1;
  }
  local_28.left = 0;
  local_28.top = 0;
  local_28.right = 0;
  local_28.bottom = 0;
  GetClientRect(*(HWND *)(param_1 + 0x40),&local_28);
  local_30 = 0;
  local_38 = 0x3001;
  (**(code **)(*(longlong *)(param_1 + 0x4e0) + 0x2c8))
            ((longlong *)(param_1 + 0x4e0),0x10000000,&local_28,param_1);
  return 0;
}


=== FUN_1400af680 1400af680

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400af680(longlong param_1)

{
  undefined1 auStack_58 [32];
  int local_38;
  undefined4 local_30;
  tagRECT local_28;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_58;
  FUN_140154984();
  local_28.left = 0;
  local_28.top = 0;
  local_28.right = 0;
  local_28.bottom = 0;
  GetClientRect(*(HWND *)(param_1 + 0x40),&local_28);
  local_38 = local_28.bottom - local_28.top;
  local_30 = 1;
  FUN_1400feba4(param_1 + 0x4e0,(ulonglong)(uint)local_28.left,local_28.top,
                local_28.right - local_28.left);
  return;
}


=== FUN_1400af700 1400af700

undefined ** FUN_1400af700(void)

{
  return &PTR_s_CPaneFrontViewRenderTarget_14038fa20;
}


=== FUN_1400af710 1400af710

undefined8 FUN_1400af710(void)

{
  return 0x14038f8e8;
}


=== FUN_1400af720 1400af720

undefined8 * FUN_1400af720(undefined8 *param_1)

{
  longlong lVar1;
  
  *param_1 = CChartRenderer::vftable;
  param_1[1] = 0;
  param_1[2] = 0;
  param_1[3] = 0;
  param_1[4] = 0;
  param_1[5] = 0;
  param_1[6] = 0;
  param_1[7] = 0;
  lVar1 = FUN_1400f3188(0x50);
  *(longlong *)lVar1 = lVar1;
  *(longlong *)(lVar1 + 8) = lVar1;
  *(longlong *)(lVar1 + 0x10) = lVar1;
  *(undefined2 *)(lVar1 + 0x18) = 0x101;
  param_1[6] = lVar1;
  param_1[8] = 0;
  FUN_1400fc220(param_1 + 9);
  *(undefined1 *)(param_1 + 0xd) = 0;
  *(undefined8 *)((longlong)param_1 + 0x6c) = 0;
  *(undefined8 *)((longlong)param_1 + 0x74) = 0;
  *(undefined8 *)((longlong)param_1 + 0x7c) = 0;
  *(undefined8 *)((longlong)param_1 + 0x84) = 0;
  *(undefined8 *)((longlong)param_1 + 0x8c) = 0;
  *(undefined8 *)((longlong)param_1 + 0x94) = 0;
  *(undefined8 *)((longlong)param_1 + 0x9c) = 0;
  *(undefined8 *)((longlong)param_1 + 0xa4) = 0;
  *(undefined8 *)((longlong)param_1 + 0xac) = 0;
  param_1[0x17] = 0;
  param_1[0x18] = 0;
  param_1[0x19] = 0;
  param_1[0x1a] = 0;
  param_1[0x1b] = 0;
  param_1[0x1c] = 0;
  param_1[0x1d] = 0;
  param_1[0x1e] = 0;
  param_1[0x1f] = 0;
  param_1[0x20] = 0;
  param_1[0x21] = 0;
  param_1[0x22] = 0;
  param_1[0x23] = 0;
  param_1[0x24] = 0;
  param_1[0x25] = 0;
  param_1[0x26] = 0;
  param_1[0x27] = 0;
  param_1[0x28] = 0;
  param_1[0x29] = 0;
  param_1[0x2a] = 0;
  param_1[0x2b] = 0;
  param_1[0x2c] = 0;
  param_1[0x2d] = 0;
  param_1[0x2e] = 0;
  param_1[0x2f] = 0;
  param_1[0x30] = 0;
  param_1[0x31] = 0;
  param_1[0x32] = 0;
  param_1[0x33] = 0;
  param_1[0x34] = 0;
  param_1[0x35] = 0;
  param_1[0x36] = 0;
  param_1[0x37] = 0;
  param_1[0x38] = 0;
  param_1[0x39] = 0;
  param_1[0x3a] = 0;
  param_1[0x3b] = 0;
  param_1[0x3c] = 0;
  param_1[0x3d] = 0;
  param_1[0x3e] = 0;
  param_1[0x3f] = 0;
  param_1[0x40] = 0;
  param_1[0x41] = 0;
  param_1[0x42] = 0;
  param_1[0x43] = 0;
  param_1[0x44] = 0;
  param_1[0x45] = 0;
  param_1[0x46] = 0;
  param_1[0x47] = 0;
  param_1[0x48] = 0;
  param_1[0x49] = 0;
  param_1[0x4a] = 0;
  param_1[0x4b] = 0;
  param_1[0x4c] = 0;
  param_1[0x4d] = 0;
  param_1[0x4e] = 0;
  param_1[0x4f] = 0;
  param_1[0x50] = 0;
  param_1[0x51] = 0;
  param_1[0x52] = 0;
  param_1[0x53] = 0;
  param_1[0x54] = 0;
  param_1[0x55] = 0;
  param_1[0x56] = 0;
  param_1[0x57] = 0;
  param_1[0x58] = 0;
  *(undefined1 *)(param_1 + 0x59) = 0;
  return param_1;
}


=== FUN_1400af990 1400af990

undefined8 FUN_1400af990(undefined8 param_1,ulonglong param_2)

{
  FUN_1400afa20();
  if ((param_2 & 1) != 0) {
    if ((param_2 & 4) == 0) {
      FUN_1400f3180();
      return param_1;
    }
    _guard_check_icall(param_1,0x3f0);
  }
  return param_1;
}


=== FUN_1400af9e0 1400af9e0

undefined8 FUN_1400af9e0(undefined8 param_1,ulonglong param_2)

{
  FUN_14000d0f0();
  if ((param_2 & 1) != 0) {
    FUN_140004c40(param_1,0x2d8);
  }
  return param_1;
}


=== FUN_1400afa20 1400afa20

void FUN_1400afa20(undefined8 *param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  
  *param_1 = CPaneFrontViewRenderTarget::vftable;
  FUN_14000d0f0(param_1 + 0x20);
  plVar4 = (longlong *)param_1[0x1f];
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


=== thunk_FUN_1400f576c 1400afaa0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

ulonglong thunk_FUN_1400f576c(longlong param_1)

{
  int iVar1;
  longlong lVar2;
  LRESULT LVar3;
  HDC pHVar4;
  ulonglong uVar5;
  undefined1 auStack_d8 [32];
  undefined1 auStack_b8 [32];
  undefined4 uStack_98;
  undefined4 uStack_94;
  undefined4 uStack_90;
  undefined4 uStack_8c;
  undefined4 uStack_88;
  undefined4 uStack_84;
  undefined4 uStack_80;
  tagRECT tStack_78;
  tagPAINTSTRUCT tStack_68;
  ulonglong uStack_18;
  
  uStack_18 = DAT_1403f19c0 ^ (ulonglong)auStack_d8;
  if (*(longlong *)(param_1 + 0xe0) != 0) {
    lVar2 = FUN_1401338c4(&PTR_s_CHwndRenderTarget_1402f0fb8);
    if (lVar2 == 0) {
      lVar2 = FUN_1401338c4(&PTR_s_CDCRenderTarget_1402f1008,*(undefined8 *)(param_1 + 0xe0));
      if (lVar2 != 0) {
        if (*(longlong *)(lVar2 + 8) == 0) {
          uStack_98 = 0;
          uStack_94 = 0x57;
          uStack_90 = 3;
          uStack_88 = 0;
          uStack_8c = 0;
          uStack_84 = 0;
          uStack_80 = 0;
          FUN_14010624c(lVar2,&uStack_98);
          if (*(longlong *)(lVar2 + 8) == 0) {
            return 0;
          }
        }
        FUN_1400fc220(auStack_b8);
        tStack_78.left = 0;
        tStack_78.top = 0;
        tStack_78.right = 0;
        tStack_78.bottom = 0;
        GetClientRect(*(HWND *)(param_1 + 0x40),&tStack_78);
        pHVar4 = BeginPaint(*(HWND *)(param_1 + 0x40),&tStack_68);
        FUN_1400fce40(auStack_b8,pHVar4);
        FUN_140105ab0(lVar2,auStack_b8,&tStack_78);
        FUN_140105a54(lVar2);
        uVar5 = SendMessageW(*(HWND *)(param_1 + 0x40),DAT_140401df8,0,lVar2);
        iVar1 = FUN_1401068ec(lVar2);
        if (iVar1 == -0x7766fff4) {
          SendMessageW(*(HWND *)(param_1 + 0x40),DAT_140401dfc,0,lVar2);
        }
        FUN_1400fd014(auStack_b8);
        EndPaint(*(HWND *)(param_1 + 0x40),&tStack_68);
        FUN_1400fc374(auStack_b8);
        return uVar5 & 0xffffffff;
      }
    }
    else if ((*(longlong *)(lVar2 + 8) != 0) ||
            (FUN_14010630c(lVar2,*(undefined8 *)(param_1 + 0x40)), *(longlong *)(lVar2 + 8) != 0)) {
      FUN_140105a54(lVar2);
      LVar3 = SendMessageW(*(HWND *)(param_1 + 0x40),DAT_140401df8,0,lVar2);
      iVar1 = FUN_1401068ec(lVar2);
      if (iVar1 == -0x7766fff4) {
        FUN_140106ca8(lVar2,*(undefined8 *)(param_1 + 0x40));
        SendMessageW(*(HWND *)(param_1 + 0x40),DAT_140401dfc,0,lVar2);
      }
      if ((int)LVar3 != 0) {
        ValidateRect(*(HWND *)(param_1 + 0x40),(RECT *)0x0);
        return 1;
      }
    }
  }
  return 0;
}


=== FUN_1400afab0 1400afab0

void FUN_1400afab0(undefined8 param_1,undefined4 param_2,undefined8 param_3,undefined8 param_4,
                  undefined4 param_5,undefined8 param_6)

{
  undefined8 uVar1;
  
  uVar1 = FUN_1400f3efc(3,0,0,0);
  FUN_1400f50dc(param_1,uVar1,&DAT_14034796c,param_2,param_3,param_4,param_5,param_6);
  return;
}


=== FUN_1400afb30 1400afb30

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

tagPOINT FUN_1400afb30(longlong param_1,tagPOINT param_2)

{
  BOOL BVar1;
  undefined1 auStack_68 [64];
  tagPOINT local_28 [2];
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  local_28[0] = param_2;
  BVar1 = GetCursorPos(local_28);
  if (BVar1 == 0) {
    *(undefined8 *)param_2 = 0;
    *(undefined8 *)((longlong)param_2 + 8) = 0;
    *(undefined8 *)((longlong)param_2 + 0x10) = 0;
    *(undefined8 *)((longlong)param_2 + 0x18) = 0;
    *(undefined8 *)((longlong)param_2 + 0x20) = 0;
    *(undefined8 *)((longlong)param_2 + 0x28) = 0;
    *(undefined8 *)((longlong)param_2 + 0x30) = 0;
    *(undefined8 *)((longlong)param_2 + 0x38) = 0;
    *(undefined8 *)((longlong)param_2 + 0x40) = 0;
    *(undefined8 *)((longlong)param_2 + 0x48) = 0;
    *(undefined8 *)((longlong)param_2 + 0x50) = 0;
    *(undefined8 *)((longlong)param_2 + 0x58) = 0;
    *(undefined1 *)param_2 = 0;
    *(undefined8 *)((longlong)param_2 + 4) = 0;
    *(undefined8 *)((longlong)param_2 + 0xc) = 0;
    *(undefined8 *)((longlong)param_2 + 0x14) = 0;
    *(undefined8 *)((longlong)param_2 + 0x1c) = 0;
    *(undefined8 *)((longlong)param_2 + 0x24) = 0;
    *(undefined8 *)((longlong)param_2 + 0x2c) = 0;
    *(undefined8 *)((longlong)param_2 + 0x34) = 0;
    *(undefined8 *)((longlong)param_2 + 0x3c) = 0;
    *(undefined8 *)((longlong)param_2 + 0x44) = 0;
    *(undefined8 *)((longlong)param_2 + 0x50) = 0;
    *(undefined8 *)((longlong)param_2 + 0x58) = 0;
  }
  else {
    ScreenToClient(*(HWND *)(param_1 + 0x40),local_28);
    FUN_1400213a0(param_1 + 0x100,param_2,(int)((float)local_28[0].x * *(float *)(param_1 + 0x3d8)),
                  (int)((float)local_28[0].y * *(float *)(param_1 + 0x3dc)));
  }
  return param_2;
}


=== FUN_1400afc30 1400afc30

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 FUN_1400afc30(undefined8 param_1,char *param_2)

{
  longlong *plVar1;
  int *piVar2;
  longlong *plVar3;
  int iVar4;
  longlong lVar5;
  undefined8 uVar6;
  longlong *plVar7;
  
  if (((*param_2 == '\0') || (*(int *)(param_2 + 0x48) != 9)) ||
     (*(longlong *)(param_2 + 0x50) == 0)) {
    plVar1 = *(longlong **)(param_2 + 0x58);
    if (plVar1 != (longlong *)0x0) {
      LOCK();
      plVar7 = plVar1 + 1;
      lVar5 = *plVar7;
      *(int *)plVar7 = (int)*plVar7 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar1)(plVar1);
        LOCK();
        piVar2 = (int *)((longlong)plVar1 + 0xc);
        iVar4 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar4 == 1) {
          (**(code **)(*plVar1 + 8))(plVar1);
        }
      }
    }
    uVar6 = 0;
  }
  else {
    plVar7 = (longlong *)0x0;
    lVar5 = FUN_1402cebe8(*(longlong *)(param_2 + 0x50),0,&ChuniChartObject::RTTI_Type_Descriptor,
                          &ChuniNote::RTTI_Type_Descriptor,0);
    plVar1 = (longlong *)(param_2 + 0x58);
    if (lVar5 == 0) {
      lVar5 = 0;
    }
    else {
      if (*plVar1 != 0) {
        LOCK();
        piVar2 = (int *)(*plVar1 + 8);
        *piVar2 = *piVar2 + 1;
        UNLOCK();
      }
      plVar7 = (longlong *)*plVar1;
    }
    if ((*(int *)(lVar5 + 0x24) == 8) ||
       ((*(int *)(lVar5 + 0x24) == 9 && (*(int *)(lVar5 + 0x28) == 1)))) {
      if (plVar7 != (longlong *)0x0) {
        LOCK();
        plVar3 = plVar7 + 1;
        lVar5 = *plVar3;
        *(int *)plVar3 = (int)*plVar3 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*plVar7)(plVar7);
          LOCK();
          piVar2 = (int *)((longlong)plVar7 + 0xc);
          iVar4 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar4 == 1) {
            (**(code **)(*plVar7 + 8))(plVar7);
          }
        }
      }
      plVar1 = (longlong *)*plVar1;
      if (plVar1 != (longlong *)0x0) {
        LOCK();
        plVar7 = plVar1 + 1;
        lVar5 = *plVar7;
        *(int *)plVar7 = (int)*plVar7 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*plVar1)(plVar1);
          LOCK();
          piVar2 = (int *)((longlong)plVar1 + 0xc);
          iVar4 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar4 == 1) {
            (**(code **)(*plVar1 + 8))(plVar1);
          }
        }
      }
      uVar6 = 0xd;
    }
    else if (DAT_140398604 < *(float *)(param_2 + 0x38)) {
      if (*(float *)(param_2 + 0x38) < _DAT_140398614) {
        if (plVar7 != (longlong *)0x0) {
          LOCK();
          plVar1 = plVar7 + 1;
          lVar5 = *plVar1;
          *(int *)plVar1 = (int)*plVar1 + -1;
          UNLOCK();
          if ((int)lVar5 == 1) {
            (**(code **)*plVar7)(plVar7);
            LOCK();
            piVar2 = (int *)((longlong)plVar7 + 0xc);
            iVar4 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar4 == 1) {
              (**(code **)(*plVar7 + 8))(plVar7);
            }
          }
        }
        plVar1 = *(longlong **)(param_2 + 0x58);
        if (plVar1 != (longlong *)0x0) {
          LOCK();
          plVar7 = plVar1 + 1;
          lVar5 = *plVar7;
          *(int *)plVar7 = (int)*plVar7 + -1;
          UNLOCK();
          if ((int)lVar5 == 1) {
            (**(code **)*plVar1)(plVar1);
            LOCK();
            piVar2 = (int *)((longlong)plVar1 + 0xc);
            iVar4 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar4 == 1) {
              (**(code **)(*plVar1 + 8))(plVar1);
            }
          }
        }
        uVar6 = 0xc;
      }
      else {
        if (plVar7 != (longlong *)0x0) {
          LOCK();
          plVar1 = plVar7 + 1;
          lVar5 = *plVar1;
          *(int *)plVar1 = (int)*plVar1 + -1;
          UNLOCK();
          if ((int)lVar5 == 1) {
            (**(code **)*plVar7)(plVar7);
            LOCK();
            piVar2 = (int *)((longlong)plVar7 + 0xc);
            iVar4 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar4 == 1) {
              (**(code **)(*plVar7 + 8))(plVar7);
            }
          }
        }
        plVar1 = *(longlong **)(param_2 + 0x58);
        if (plVar1 != (longlong *)0x0) {
          LOCK();
          plVar7 = plVar1 + 1;
          lVar5 = *plVar7;
          *(int *)plVar7 = (int)*plVar7 + -1;
          UNLOCK();
          if ((int)lVar5 == 1) {
            (**(code **)*plVar1)(plVar1);
            LOCK();
            piVar2 = (int *)((longlong)plVar1 + 0xc);
            iVar4 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar4 == 1) {
              (**(code **)(*plVar1 + 8))(plVar1);
            }
          }
        }
        uVar6 = 0xf;
      }
    }
    else {
      if (plVar7 != (longlong *)0x0) {
        LOCK();
        plVar1 = plVar7 + 1;
        lVar5 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*plVar7)(plVar7);
          LOCK();
          piVar2 = (int *)((longlong)plVar7 + 0xc);
          iVar4 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar4 == 1) {
            (**(code **)(*plVar7 + 8))(plVar7);
          }
        }
      }
      plVar1 = *(longlong **)(param_2 + 0x58);
      if (plVar1 != (longlong *)0x0) {
        LOCK();
        plVar7 = plVar1 + 1;
        lVar5 = *plVar7;
        *(int *)plVar7 = (int)*plVar7 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*plVar1)(plVar1);
          LOCK();
          piVar2 = (int *)((longlong)plVar1 + 0xc);
          iVar4 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar4 == 1) {
            (**(code **)(*plVar1 + 8))(plVar1);
          }
        }
      }
      uVar6 = 0xe;
    }
  }
  return uVar6;
}


=== FUN_1400afed0 1400afed0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400afed0(longlong param_1)

{
  undefined8 uVar1;
  bool bVar2;
  undefined1 auStack_38 [32];
  float local_18;
  float local_14;
  ulonglong local_10;
  
  local_10 = DAT_1403f19c0 ^ (ulonglong)auStack_38;
  uVar1 = FUN_1400f5620();
  if ((int)uVar1 == -1) {
    return uVar1;
  }
  FUN_1400f5994(param_1,1,0);
  uVar1 = FUN_1400f605c(param_1);
  FUN_140106a1c(uVar1,&local_18);
  local_14 = DAT_1403987c8 / local_14;
  *(float *)(param_1 + 0x3d8) = DAT_1403987c8 / local_18;
  *(float *)(param_1 + 0x3dc) = local_14;
  bVar2 = DAT_140406751 == '\0';
  uVar1 = FUN_1400f605c(param_1);
  FUN_140106e58(uVar1,bVar2);
  uVar1 = FUN_1400f605c(param_1);
  *(undefined8 *)(param_1 + 0x128) = uVar1;
  FUN_140019af0(param_1 + 0x100);
  return 0;
}


=== FUN_1400affb0 1400affb0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 FUN_1400affb0(longlong param_1)

{
  char cVar1;
  BOOL BVar2;
  longlong lVar3;
  undefined1 auStack_98 [32];
  undefined8 local_78;
  undefined8 uStack_70;
  tagRECT local_68;
  undefined8 local_58;
  undefined8 uStack_50;
  undefined8 local_48;
  undefined8 uStack_40;
  undefined8 local_38;
  undefined8 uStack_30;
  undefined8 local_28;
  undefined4 local_20;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_98;
  if (*(longlong *)(param_1 + 0xe8) != 0) {
    BVar2 = IsWindowVisible(*(HWND *)(param_1 + 0x40));
    if (BVar2 != 0) {
      local_68.left = 0;
      local_68.top = 0;
      local_68.right = 0;
      local_68.bottom = 0;
      GetClientRect(*(HWND *)(param_1 + 0x40),&local_68);
      *(int *)(*(longlong *)(param_1 + 0xf0) + 0x20) =
           (int)((float)(local_68.right - local_68.left) * *(float *)(param_1 + 0x3d8));
      lVar3 = param_1 + 0x100;
      *(int *)(*(longlong *)(param_1 + 0xf0) + 0x24) =
           (int)((float)(local_68.bottom - local_68.top) * *(float *)(param_1 + 0x3d8));
      if (((*(longlong *)(param_1 + 0x108) != 0) && (*(longlong *)(param_1 + 0x120) != 0)) &&
         (*(longlong *)(param_1 + 0x128) != 0)) {
        local_28 = 0;
        local_58 = 0;
        uStack_50 = 0;
        local_20 = 0;
        local_48 = 0;
        uStack_40 = 0;
        local_38 = 0;
        uStack_30 = 0;
        cVar1 = FUN_1400212c0(lVar3,&local_58);
        if (cVar1 != '\0') {
          local_78 = _DAT_140398920;
          uStack_70 = _UNK_140398928;
          FUN_140105b60(*(undefined8 *)(param_1 + 0x128),&local_78);
          *(undefined1 *)(param_1 + 0x3c8) = 1;
          FUN_140021800(lVar3,&local_58);
          FUN_140021fe0(lVar3,&local_58,0);
          FUN_140022160(lVar3,&local_58);
        }
      }
    }
  }
  return 1;
}


=== FUN_1400b0120 1400b0120

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400b0120(longlong param_1)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong lVar4;
  undefined4 uVar5;
  int iVar6;
  HCURSOR pHVar7;
  undefined1 *puVar8;
  longlong lVar9;
  LPCWSTR lpCursorName;
  longlong *plVar10;
  undefined8 uVar11;
  longlong *plVar12;
  undefined8 uVar13;
  undefined1 uVar14;
  bool bVar15;
  undefined8 extraout_XMM0_Qa;
  undefined4 uVar16;
  undefined4 uVar17;
  undefined4 uVar18;
  undefined4 uVar19;
  undefined4 uVar20;
  undefined4 uVar21;
  undefined4 uVar22;
  undefined4 uVar23;
  undefined4 uVar24;
  undefined4 uVar25;
  undefined4 uVar26;
  undefined4 uVar27;
  undefined1 auStack_1c8 [32];
  int local_1a8;
  undefined4 local_1a0;
  undefined1 local_198;
  undefined1 local_188;
  undefined8 local_184;
  undefined8 uStack_17c;
  undefined8 local_174;
  undefined4 local_16c;
  undefined8 local_168;
  undefined8 uStack_160;
  undefined8 local_158;
  undefined4 local_150;
  undefined4 local_14c;
  undefined8 local_148;
  undefined4 local_140;
  undefined8 local_138;
  longlong *plStack_130;
  int local_128 [2];
  int local_120;
  undefined4 local_118;
  undefined1 local_108 [4];
  undefined4 local_104;
  undefined4 uStack_100;
  undefined4 uStack_fc;
  undefined4 uStack_f8;
  undefined8 local_f4;
  undefined4 local_ec;
  undefined4 local_e8;
  undefined4 uStack_e4;
  undefined4 uStack_e0;
  undefined4 uStack_dc;
  undefined8 local_d8;
  undefined4 local_d0;
  undefined4 local_cc;
  undefined4 local_c8;
  undefined4 local_c4;
  undefined4 local_c0;
  undefined8 local_b8;
  longlong *local_b0;
  tagPOINT local_a8;
  undefined8 local_a0;
  longlong *plStack_98;
  ulonglong local_80;
  
  local_80 = DAT_1403f19c0 ^ (ulonglong)auStack_1c8;
  if (*(longlong *)(param_1 + 0xe8) == 0) {
    return;
  }
  if (*(char *)(*(longlong *)(param_1 + 0xf0) + 0x138) == '\0') {
    if (*(char *)(*(longlong *)(param_1 + 0xf0) + 0x30) != '\0') {
      pHVar7 = LoadCursorW((HINSTANCE)0x0,(LPCWSTR)0x7f88);
      SetCursor(pHVar7);
      return;
    }
    uVar14 = 0;
    local_188 = 0;
    local_184 = 0;
    uStack_17c = 0;
    uVar16 = 0;
    local_174 = 0;
    local_16c = 0;
    uVar17 = 0;
    uVar18 = 0;
    uVar19 = 0;
    uVar20 = 0;
    local_168 = 0;
    uStack_160 = 0;
    local_158 = 0;
    local_150 = 0;
    uVar21 = 0;
    local_14c = 0;
    local_148 = 0;
    local_140 = 0;
    local_138 = 0;
    plStack_130 = (longlong *)0x0;
    if (DAT_1404066cc - 0x8016U < 2) {
      puVar8 = (undefined1 *)FUN_1400afb30(param_1,local_108);
      uVar14 = *puVar8;
      uVar22 = *(undefined4 *)(puVar8 + 4);
      uVar23 = *(undefined4 *)(puVar8 + 8);
      local_184 = *(undefined8 *)(puVar8 + 4);
      uVar24 = *(undefined4 *)(puVar8 + 0xc);
      uVar25 = *(undefined4 *)(puVar8 + 0x10);
      uStack_17c = *(undefined8 *)(puVar8 + 0xc);
      local_174 = *(undefined8 *)(puVar8 + 0x14);
      uVar26 = (undefined4)local_174;
      uVar27 = (undefined4)((ulonglong)local_174 >> 0x20);
      local_16c = *(undefined4 *)(puVar8 + 0x1c);
      uVar17 = *(undefined4 *)(puVar8 + 0x20);
      uVar18 = *(undefined4 *)(puVar8 + 0x24);
      local_168 = *(undefined8 *)(puVar8 + 0x20);
      uVar19 = *(undefined4 *)(puVar8 + 0x28);
      uVar20 = *(undefined4 *)(puVar8 + 0x2c);
      uStack_160 = *(undefined8 *)(puVar8 + 0x28);
      uVar11 = *(undefined8 *)(puVar8 + 0x30);
      uVar16 = *(undefined4 *)(puVar8 + 0x38);
      uVar21 = *(undefined4 *)(puVar8 + 0x3c);
      local_148 = *(undefined8 *)(puVar8 + 0x40);
      local_140 = *(undefined4 *)(puVar8 + 0x48);
      uVar13 = *(undefined8 *)(puVar8 + 0x50);
      plVar12 = *(longlong **)(puVar8 + 0x58);
      *(undefined8 *)(puVar8 + 0x50) = 0;
      *(undefined8 *)(puVar8 + 0x58) = 0;
      local_188 = uVar14;
      local_158 = uVar11;
      local_150 = uVar16;
      local_14c = uVar21;
      local_138 = uVar13;
      plStack_130 = plVar12;
      if (local_b0 != (longlong *)0x0) {
        LOCK();
        plVar10 = local_b0 + 1;
        lVar9 = *plVar10;
        *(int *)plVar10 = (int)*plVar10 + -1;
        UNLOCK();
        if ((int)lVar9 == 1) {
          (**(code **)*local_b0)(local_b0);
          LOCK();
          piVar1 = (int *)((longlong)local_b0 + 0xc);
          iVar6 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*local_b0 + 8))(local_b0);
          }
        }
      }
    }
    else {
      plVar12 = (longlong *)0x0;
      uVar13 = 0;
      uVar11 = 0;
      uVar26 = 0;
      uVar27 = 0;
      local_184._0_4_ = 0;
      local_184._4_4_ = 0;
      uStack_17c._0_4_ = 0;
      uStack_17c._4_4_ = 0;
      uVar22 = (undefined4)local_184;
      uVar23 = local_184._4_4_;
      uVar24 = (undefined4)uStack_17c;
      uVar25 = uStack_17c._4_4_;
    }
    uVar5 = local_16c;
    local_1a8 = 0;
    lVar9 = FUN_1402cebe8(uVar13,0,&ChuniChartObject::RTTI_Type_Descriptor,
                          &ChuniNote::RTTI_Type_Descriptor);
    plVar10 = (longlong *)0x0;
    if (lVar9 != 0) {
      if (plVar12 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar12 + 1) = (int)plVar12[1] + 1;
        UNLOCK();
      }
      plVar10 = plVar12;
    }
    local_f4 = CONCAT44(uVar27,uVar26);
    local_c8 = (undefined4)local_148;
    local_c4 = local_148._4_4_;
    local_c0 = local_140;
    if (plVar12 != (longlong *)0x0) {
      LOCK();
      *(int *)(plVar12 + 1) = (int)plVar12[1] + 1;
      UNLOCK();
    }
    local_108[0] = uVar14;
    local_104 = uVar22;
    uStack_100 = uVar23;
    uStack_fc = uVar24;
    uStack_f8 = uVar25;
    local_ec = uVar5;
    local_e8 = uVar17;
    uStack_e4 = uVar18;
    uStack_e0 = uVar19;
    uStack_dc = uVar20;
    local_d8 = uVar11;
    local_d0 = uVar16;
    local_cc = uVar21;
    local_b8 = uVar13;
    local_b0 = plVar12;
    iVar6 = FUN_1400afc30(extraout_XMM0_Qa,local_108);
    if (iVar6 == 0xc) {
      lpCursorName = (LPCWSTR)0x7f86;
    }
    else if (iVar6 == 0xd) {
      lpCursorName = (LPCWSTR)0x7f85;
    }
    else if ((iVar6 == 0xe) || (iVar6 == 0xf)) {
      lpCursorName = (LPCWSTR)0x7f84;
    }
    else {
      lpCursorName = (LPCWSTR)0x7f00;
    }
    pHVar7 = LoadCursorW((HINSTANCE)0x0,lpCursorName);
    SetCursor(pHVar7);
    if (plVar10 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar10 + 1;
      lVar9 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar9 == 1) {
        (**(code **)*plVar10)(plVar10);
        LOCK();
        piVar1 = (int *)((longlong)plVar10 + 0xc);
        iVar6 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar6 == 1) {
          (**(code **)(*plVar10 + 8))(plVar10);
        }
      }
    }
    if (plVar12 == (longlong *)0x0) {
      return;
    }
    LOCK();
    plVar10 = plVar12 + 1;
    lVar9 = *plVar10;
    *(int *)plVar10 = (int)*plVar10 + -1;
    UNLOCK();
    if ((int)lVar9 != 1) {
      return;
    }
    (**(code **)*plVar12)(plVar12);
    LOCK();
    piVar1 = (int *)((longlong)plVar12 + 0xc);
    iVar6 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar6 == 1) {
      (**(code **)(*plVar12 + 8))(plVar12);
      return;
    }
    return;
  }
  GetCursorPos(&local_a8);
  ScreenToClient(*(HWND *)(param_1 + 0x40),&local_a8);
  FUN_140021560(param_1 + 0x100,&local_a0,(int)((float)local_a8.x * *(float *)(param_1 + 0x3d8)),
                (int)((float)local_a8.y * *(float *)(param_1 + 0x3dc)));
  local_a8.x = local_a8.x - *(int *)(*(longlong *)(param_1 + 0xf0) + 0x150);
  local_a8.y = local_a8.y - *(int *)(*(longlong *)(param_1 + 0xf0) + 0x154);
  FUN_140021560(param_1 + 0x100,local_128,(int)((float)local_a8.x * *(float *)(param_1 + 0x3d8)),
                (int)((float)local_a8.y * *(float *)(param_1 + 0x3dc)));
  iVar6 = 0x20;
  if (*(char *)(*(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x180) + 0xc) == '\0') {
    iVar6 = 0x10;
  }
  if ((DAT_1404066cc != 0x8016) && (DAT_1404066cc != 0x8017)) {
    return;
  }
  lVar9 = *(longlong *)(param_1 + 0xf0);
  iVar3 = *(int *)(lVar9 + 0x13c);
  if (iVar3 == 0xc) {
    if ((DAT_1404066da == '\0') || (*(int *)(*(longlong *)(lVar9 + 0x140) + 0x24) == 8)) {
      local_198 = 1;
    }
    else {
      local_198 = 0;
    }
    local_120 = iVar6 - *(int *)(*(longlong *)(lVar9 + 0x140) + 0x3c);
    if (local_128[0] < local_120) {
      local_120 = local_128[0];
    }
    local_1a0 = local_118;
    local_1a8 = -0x1000000;
  }
  else {
    if (iVar3 == 0xd) {
      lVar9 = *(longlong *)(lVar9 + 0x140);
      local_a0 = 0;
      plStack_98 = (longlong *)0x0;
      lVar4 = *(longlong *)(lVar9 + 0x78);
      if (lVar4 != 0) {
        iVar6 = *(int *)(lVar4 + 8);
        do {
          if (iVar6 == 0) goto LAB_1400b0642;
          LOCK();
          iVar3 = *(int *)(lVar4 + 8);
          bVar15 = iVar6 == iVar3;
          if (bVar15) {
            *(int *)(lVar4 + 8) = iVar6 + 1;
          }
          else {
            iVar6 = iVar3;
          }
          UNLOCK();
        } while (!bVar15);
        local_a0 = *(longlong *)(lVar9 + 0x70);
        plStack_98 = *(longlong **)(lVar9 + 0x78);
      }
LAB_1400b0642:
      plVar12 = plStack_98;
      plVar10 = (longlong *)(*(longlong *)(param_1 + 0xf0) + 0x140);
      iVar6 = *(int *)(*plVar10 + 0x24);
      if ((iVar6 == 8) && (local_a0 != 0)) {
        local_198 = 1;
        local_1a0 = local_118;
        local_1a8 = -0x1000000;
        FUN_1400c48d0(*(undefined8 *)(param_1 + 0xe8),&local_a0,0xff000000);
        plVar12 = plStack_98;
      }
      else {
        if ((DAT_1404066da == '\0') || (iVar6 == 8)) {
          local_198 = 1;
        }
        else {
          local_198 = 0;
        }
        local_1a0 = local_118;
        local_1a8 = -0x1000000;
        FUN_1400c48d0(*(undefined8 *)(param_1 + 0xe8),plVar10,0xff000000);
      }
      if (plVar12 != (longlong *)0x0) {
        LOCK();
        plVar10 = plVar12 + 1;
        lVar9 = *plVar10;
        *(int *)plVar10 = (int)*plVar10 + -1;
        UNLOCK();
        if ((int)lVar9 == 1) {
          (**(code **)*plVar12)(plVar12);
          LOCK();
          piVar1 = (int *)((longlong)plVar12 + 0xc);
          iVar6 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plVar12 + 8))(plVar12);
          }
        }
      }
      goto LAB_1400b076f;
    }
    if (iVar3 == 0xe) {
      lVar4 = *(longlong *)(lVar9 + 0x140);
      local_1a8 = (*(int *)(lVar4 + 0x38) - local_120) + *(int *)(lVar4 + 0x3c);
      if ((*(int *)(lVar4 + 0x24) == 10) && (*(int *)(lVar4 + 0x28) == 2)) {
        local_1a8 = local_1a8 + *(int *)(lVar4 + 0x3c) / 2 + *(int *)(lVar4 + 0x38);
      }
      if ((DAT_1404066da == '\0') || (*(int *)(lVar4 + 0x24) == 8)) {
        local_198 = 1;
      }
      else {
        local_198 = 0;
      }
      local_1a0 = 0xff000000;
    }
    else {
      if (iVar3 != 0xf) goto LAB_1400b076f;
      lVar4 = *(longlong *)(lVar9 + 0x140);
      local_1a8 = (local_a0._4_4_ - *(int *)(lVar4 + 0x38)) + 1;
      if ((*(int *)(lVar4 + 0x24) == 10) && (*(int *)(lVar4 + 0x28) == 2)) {
        local_1a8 = local_1a8 + *(int *)(lVar4 + 0x3c) / 2 + *(int *)(lVar4 + 0x38);
      }
      if ((DAT_1404066da == '\0') || (*(int *)(lVar4 + 0x24) == 8)) {
        local_198 = 1;
      }
      else {
        local_198 = 0;
      }
      local_1a0 = 0xff000000;
      local_120 = -0x1000000;
    }
  }
  FUN_1400c48d0(*(longlong *)(param_1 + 0xe8),lVar9 + 0x140,local_120,0xff000000);
LAB_1400b076f:
  lVar9 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
  if (*(longlong *)(lVar9 + 0x30) - *(longlong *)(lVar9 + 0x28) >> 4 != 0) {
    FUN_1401643b8(*(longlong *)(param_1 + 0xe8),0,0x7001,0);
  }
  return;
}


=== FUN_1400b07f0 1400b07f0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400b07f0(longlong param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  undefined4 uVar6;
  HWND pHVar7;
  longlong lVar8;
  longlong *plVar9;
  undefined1 auStack_148 [32];
  undefined4 local_128;
  undefined1 local_118 [12];
  undefined8 uStack_10c;
  undefined8 local_104;
  undefined4 local_fc;
  undefined8 local_f8;
  undefined8 uStack_f0;
  undefined8 local_e8;
  undefined4 local_e0;
  undefined4 local_dc;
  undefined4 local_d8;
  undefined4 local_d4;
  undefined4 local_d0;
  undefined8 local_c8;
  longlong *local_c0;
  undefined1 local_a8 [4];
  undefined4 local_a4;
  undefined8 uStack_9c;
  undefined8 local_94;
  undefined4 local_8c;
  undefined8 local_88;
  undefined4 uStack_80;
  undefined4 uStack_7c;
  undefined4 uStack_78;
  undefined4 uStack_74;
  undefined4 local_70;
  undefined4 local_6c;
  undefined4 local_68;
  undefined4 local_64;
  undefined4 local_60;
  undefined8 local_58;
  longlong *local_50;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_148;
  FUN_1400fed54();
  if ((*(longlong *)(param_1 + 0xe8) != 0) &&
     (*(char *)(*(longlong *)(param_1 + 0xf0) + 0x30) == '\0')) {
    pHVar7 = SetCapture(*(HWND *)(param_1 + 0x40));
    CWnd::FromHandle(pHVar7);
    lVar8 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
    if (*(int *)(lVar8 + 0x10) < 1) {
      if (*(longlong *)(lVar8 + 0x28) != *(longlong *)(lVar8 + 0x30)) {
        FUN_140020260();
        *(undefined8 *)(lVar8 + 0x30) = *(undefined8 *)(lVar8 + 0x28);
      }
    }
    *(int *)(lVar8 + 0x10) = *(int *)(lVar8 + 0x10) + 1;
    plVar9 = (longlong *)0x0;
    uStack_7c = 0;
    uStack_78 = 0;
    lVar8 = *(longlong *)(param_1 + 0xf0);
    *(undefined1 *)(lVar8 + 0x138) = 0;
    *(undefined4 *)(lVar8 + 0x13c) = 0;
    *(undefined8 *)(lVar8 + 0x140) = 0;
    plVar4 = *(longlong **)(lVar8 + 0x148);
    *(undefined8 *)(lVar8 + 0x148) = 0;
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
    *(undefined4 *)(lVar8 + 0x150) = 0;
    *(undefined4 *)(lVar8 + 0x154) = 0;
    *(undefined4 *)(lVar8 + 0x158) = 0;
    *(undefined4 *)(lVar8 + 0x15c) = 0;
    *(undefined4 *)(lVar8 + 0x160) = 0;
    *(undefined8 *)(lVar8 + 0x164) = 0;
    if ((DAT_1404066cc == 0x8016) || (DAT_1404066cc == 0x8017)) {
      FUN_1400afb30(param_1,local_a8);
      *(undefined1 *)(*(longlong *)(param_1 + 0xf0) + 0x138) = 1;
      local_118[0] = local_a8[0];
      uStack_10c = uStack_9c;
      local_104 = local_94;
      local_fc = local_8c;
      uStack_f0 = CONCAT44(uStack_7c,uStack_80);
      local_f8 = local_88;
      local_e8 = CONCAT44(uStack_74,uStack_78);
      local_e0 = local_70;
      local_dc = local_6c;
      local_d8 = local_68;
      local_d4 = local_64;
      local_d0 = local_60;
      if (local_50 != (longlong *)0x0) {
        LOCK();
        *(int *)(local_50 + 1) = (int)local_50[1] + 1;
        UNLOCK();
      }
      local_c8 = local_58;
      local_c0 = local_50;
      uVar6 = FUN_1400afc30(local_50,local_118);
      *(undefined4 *)(*(longlong *)(param_1 + 0xf0) + 0x13c) = uVar6;
      *(undefined4 *)(*(longlong *)(param_1 + 0xf0) + 0x150) = local_68;
      *(undefined4 *)(*(longlong *)(param_1 + 0xf0) + 0x154) = local_64;
      local_128 = 0;
      lVar8 = FUN_1402cebe8(local_58,0,&ChuniChartObject::RTTI_Type_Descriptor,
                            &ChuniNote::RTTI_Type_Descriptor);
      if (lVar8 == 0) {
        lVar8 = 0;
      }
      else {
        plVar9 = local_50;
        if (local_50 != (longlong *)0x0) {
          LOCK();
          *(int *)(local_50 + 1) = (int)local_50[1] + 1;
          UNLOCK();
        }
      }
      lVar5 = *(longlong *)(param_1 + 0xf0);
      *(longlong *)(lVar5 + 0x140) = lVar8;
      plVar4 = *(longlong **)(lVar5 + 0x148);
      *(longlong **)(lVar5 + 0x148) = plVar9;
      if (plVar4 != (longlong *)0x0) {
        LOCK();
        plVar9 = plVar4 + 1;
        lVar8 = *plVar9;
        *(int *)plVar9 = (int)*plVar9 + -1;
        UNLOCK();
        if ((int)lVar8 == 1) {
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
      *(undefined4 *)(*(longlong *)(param_1 + 0xf0) + 0x158) = local_a4;
      *(undefined4 *)(*(longlong *)(param_1 + 0xf0) + 0x15c) = local_8c;
      if (local_50 != (longlong *)0x0) {
        LOCK();
        plVar4 = local_50 + 1;
        lVar8 = *plVar4;
        *(int *)plVar4 = (int)*plVar4 + -1;
        UNLOCK();
        if ((int)lVar8 == 1) {
          (**(code **)*local_50)(local_50);
          LOCK();
          piVar2 = (int *)((longlong)local_50 + 0xc);
          iVar3 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar3 == 1) {
            (**(code **)(*local_50 + 8))(local_50);
          }
        }
      }
    }
  }
  return;
}


=== FUN_1400b0b20 1400b0b20

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400b0b20(longlong param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  undefined1 auStack_98 [32];
  undefined1 local_78 [88];
  longlong *local_20;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_98;
  if (*(longlong *)(param_1 + 0xe8) != 0) {
    if ((*(char *)(*(longlong *)(param_1 + 0xf0) + 0x138) != '\0') &&
       (FUN_1400afb30(param_1,local_78), local_20 != (longlong *)0x0)) {
      LOCK();
      plVar1 = local_20 + 1;
      lVar4 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*local_20)(local_20);
        LOCK();
        piVar2 = (int *)((longlong)local_20 + 0xc);
        iVar3 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*local_20 + 8))(local_20);
        }
      }
    }
    FUN_1400cfeb0(*(undefined8 *)(param_1 + 0xe8));
  }
  ReleaseCapture();
  *(undefined1 *)(*(longlong *)(param_1 + 0xf0) + 0x138) = 0;
  *(undefined4 *)(*(longlong *)(param_1 + 0xf0) + 0x13c) = 0;
  return;
}


=== FUN_1400b0c20 1400b0c20

undefined8 FUN_1400b0c20(longlong param_1,uint param_2,short param_3)

{
  int iVar1;
  int iVar2;
  undefined4 uVar3;
  double dVar4;
  
  iVar2 = (int)param_3 + *(int *)(param_1 + 0x3e0);
  *(int *)(param_1 + 0x3e0) = iVar2;
  iVar1 = -iVar2;
  if (-iVar2 < 0) {
    iVar1 = iVar2;
  }
  if (iVar1 < 0x78) {
    return 1;
  }
  uVar3 = 0;
  *(undefined4 *)(param_1 + 0x3e0) = 0;
  if ((param_2 >> 2 & 1) != 0) {
    return 1;
  }
  if ((param_2 >> 3 & 1) == 0) {
    iVar1 = *(int *)(param_1 + 0x3e4) - ((int)(iVar2 + (iVar2 >> 0x1f & 3U)) >> 2);
    *(int *)(param_1 + 0x3e4) = iVar1;
    if ((0 < iVar1) || (uVar3 = 0xfffffe98, iVar1 < -0x168)) {
      *(undefined4 *)(param_1 + 0x3e4) = uVar3;
    }
    FUN_140021240(param_1 + 0x100,param_1 + 0x3e4,*(undefined4 *)(param_1 + 1000));
    RedrawWindow(*(HWND *)(param_1 + 0x40),(RECT *)0x0,(HRGN)0x0,0x105);
    return 1;
  }
  iVar1 = -1;
  if (0 < iVar2) {
    iVar1 = 1;
  }
  iVar1 = *(int *)(param_1 + 1000) + iVar1;
  *(int *)(param_1 + 1000) = iVar1;
  dVar4 = DAT_140398678;
  if (iVar1 < 0) {
    *(undefined4 *)(param_1 + 1000) = 0;
    *(undefined4 *)(param_1 + 0x3d4) = 0;
    goto LAB_1400b0d3b;
  }
  if (iVar1 < 5) {
    *(int *)(param_1 + 0x3d4) = iVar1;
    if (iVar1 < 1) {
      dVar4 = DAT_140398678;
      goto LAB_1400b0d3b;
    }
    if (iVar1 == 1) {
      dVar4 = DAT_140398698;
      goto LAB_1400b0d3b;
    }
    if (iVar1 == 2) {
      dVar4 = DAT_1403986b0;
      goto LAB_1400b0d3b;
    }
    if (iVar1 == 3) {
      dVar4 = DAT_1403986c8;
      goto LAB_1400b0d3b;
    }
  }
  else {
    *(undefined4 *)(param_1 + 1000) = 4;
    *(undefined4 *)(param_1 + 0x3d4) = 4;
  }
  dVar4 = DAT_1403986e0;
LAB_1400b0d3b:
  iVar2 = -0x168 - (int)(DAT_140398838 / dVar4);
  iVar1 = *(int *)(param_1 + 0x3e4);
  if (iVar1 < iVar2) {
    iVar1 = iVar2;
  }
  *(int *)(param_1 + 0x3e4) = iVar1;
  *(int *)(param_1 + 0x3d0) = iVar1;
  RedrawWindow(*(HWND *)(param_1 + 0x40),(RECT *)0x0,(HRGN)0x0,0x105);
  return 1;
}


=== FUN_1400b0dd0 1400b0dd0

void FUN_1400b0dd0(longlong param_1)

{
  FUN_1400b0fb0(param_1 + 0x10);
  return;
}


=== FUN_1400b0de0 1400b0de0

undefined8 * FUN_1400b0de0(undefined8 *param_1,ulonglong param_2)

{
  *param_1 = std::_Ref_count_obj2<CMargreteViewState>::vftable;
  if ((param_2 & 1) != 0) {
    FUN_140004c40(param_1,400);
  }
  return param_1;
}


=== FUN_1400b0e10 1400b0e10

undefined8 * FUN_1400b0e10(undefined8 *param_1)

{
  *(undefined4 *)(param_1 + 1) = 1;
  *param_1 = std::_Ref_count_obj2<CMargreteViewState>::vftable;
  *(undefined4 *)((longlong)param_1 + 0xc) = 1;
  FUN_1402d2e00(param_1 + 3,0,0x178);
  param_1[2] = 0;
  param_1[3] = 0;
  *(undefined2 *)(param_1 + 4) = 0;
  *(undefined1 *)((longlong)param_1 + 0x22) = 0;
  *(undefined8 *)((longlong)param_1 + 0x24) = 0;
  param_1[9] = &DAT_1404066d0;
  param_1[0x27] = &DAT_1404066d8;
  param_1[0x28] = &DAT_1404066d4;
  param_1[6] = 0;
  param_1[7] = 0;
  *(undefined1 *)(param_1 + 8) = 0;
  param_1[10] = 0;
  *(undefined4 *)(param_1 + 0xb) = 0;
  *(undefined1 *)((longlong)param_1 + 0x5c) = 0;
  param_1[0xc] = 0;
  param_1[0xd] = 0;
  *(undefined1 *)(param_1 + 0xe) = 0;
  *(undefined8 *)((longlong)param_1 + 0x74) = 0;
  *(undefined8 *)((longlong)param_1 + 0x7c) = 0;
  param_1[0x11] = 0;
  param_1[0x12] = 0;
  param_1[0x13] = 0;
  param_1[0x14] = 0;
  param_1[0x15] = 0;
  param_1[0x16] = 0;
  param_1[0x17] = 0;
  param_1[0x18] = 0;
  param_1[0x19] = 0;
  param_1[0x1a] = 0;
  param_1[0x1b] = 0;
  param_1[0x1c] = 0;
  *(undefined1 *)(param_1 + 0x1d) = 0;
  *(undefined8 *)((longlong)param_1 + 0xec) = 0;
  *(undefined8 *)((longlong)param_1 + 0xf4) = 0;
  param_1[0x20] = 0;
  param_1[0x21] = 0;
  param_1[0x22] = 0;
  *(undefined1 *)(param_1 + 0x23) = 0;
  *(undefined8 *)((longlong)param_1 + 0x11c) = 0;
  *(undefined4 *)((longlong)param_1 + 0x124) = 0;
  *(undefined4 *)(param_1 + 0x25) = 0x3f800000;
  *(undefined1 *)((longlong)param_1 + 300) = 0;
  *(undefined4 *)(param_1 + 0x26) = 4;
  *(undefined1 *)(param_1 + 0x29) = 0;
  *(undefined4 *)((longlong)param_1 + 0x14c) = 0;
  param_1[0x2a] = 0;
  param_1[0x2b] = 0;
  param_1[0x2c] = 0;
  param_1[0x2d] = 0;
  *(undefined4 *)(param_1 + 0x2e) = 0;
  *(undefined8 *)((longlong)param_1 + 0x174) = 0;
  *(undefined1 *)(param_1 + 0x30) = 0;
  *(undefined8 *)((longlong)param_1 + 0x184) = 0;
  *(undefined4 *)((longlong)param_1 + 0x18c) = 1;
  return param_1;
}


=== FUN_1400b0fb0 1400b0fb0

void FUN_1400b0fb0(longlong param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  
  plVar4 = *(longlong **)(param_1 + 0x148);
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
  FUN_1400200e0(param_1 + 0xf0);
  FUN_14004cda0(param_1 + 0xc0);
  FUN_1400201d0(param_1 + 0xa8);
  FUN_14004cda0(param_1 + 0x90);
  FUN_1400201d0(param_1 + 0x78);
  plVar4 = *(longlong **)(param_1 + 8);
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
  return;
}


=== FUN_1400b1080 1400b1080

undefined4 FUN_1400b1080(longlong param_1)

{
  return *(undefined4 *)(param_1 + 0x474);
}


=== FUN_1400b1090 1400b1090

undefined4 FUN_1400b1090(void)

{
  return DAT_140404280;
}


=== FUN_1400b10a0 1400b10a0

void FUN_1400b10a0(longlong *param_1)

{
                    /* WARNING: Could not recover jumptable at 0x0001400b10ae. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (**(code **)(*param_1 + 0x620))(param_1,0,0,3);
  return;
}


=== FUN_1400b10c0 1400b10c0

void FUN_1400b10c0(longlong *param_1)

{
                    /* WARNING: Could not recover jumptable at 0x0001400b10cc. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (**(code **)(*param_1 + 0x5f8))(param_1,param_1,0,0);
  return;
}


=== FUN_1400b10e0 1400b10e0

undefined4 FUN_1400b10e0(longlong param_1)

{
  return *(undefined4 *)(param_1 + 0x420);
}


=== FUN_1400b10f0 1400b10f0

void FUN_1400b10f0(undefined8 param_1,LPRECT param_2,LPRECT param_3)

{
  SetRectEmpty(param_2);
                    /* WARNING: Could not recover jumptable at 0x0001400b110a. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  SetRectEmpty(param_3);
  return;
}


=== FUN_1400b1120 1400b1120

undefined8 * FUN_1400b1120(undefined8 param_1,undefined8 *param_2)

{
  *param_2 = 0;
  return param_2;
}


=== FUN_1400b1130 1400b1130

undefined4 FUN_1400b1130(longlong param_1)

{
  return *(undefined4 *)(param_1 + 0x218);
}


=== FUN_1400b1140 1400b1140

void FUN_1400b1140(longlong param_1,undefined4 param_2)

{
  *(undefined4 *)(param_1 + 0x218) = param_2;
  return;
}


=== FUN_1400b1150 1400b1150

bool FUN_1400b1150(longlong param_1)

{
  return *(int *)(param_1 + 0x218) == 0;
}


=== FUN_1400b1160 1400b1160

void FUN_1400b1160(longlong param_1,undefined8 *param_2)

{
  *param_2 = *(undefined8 *)(param_1 + 0x200);
  return;
}


=== FUN_1400b1170 1400b1170

undefined4 FUN_1400b1170(longlong param_1)

{
  return *(undefined4 *)(param_1 + 0x214);
}


=== FUN_1400b1180 1400b1180

void FUN_1400b1180(longlong param_1,undefined4 param_2)

{
  *(undefined4 *)(param_1 + 0x100) = param_2;
  return;
}


=== FUN_1400b1190 1400b1190

void FUN_1400b1190(longlong param_1,undefined4 param_2)

{
  *(undefined4 *)(param_1 + 0x108) = param_2;
  return;
}


=== FUN_1400b11a0 1400b11a0

void FUN_1400b11a0(longlong param_1,undefined4 param_2)

{
  *(undefined4 *)(param_1 + 0x104) = param_2;
  return;
}


=== FUN_1400b11b0 1400b11b0

void FUN_1400b11b0(longlong param_1,uint param_2)

{
  *(uint *)(param_1 + 0x104) = *(uint *)(param_1 + 0x104) & 0xffff0fff | param_2;
  return;
}


=== FUN_1400b11d0 1400b11d0

undefined4 FUN_1400b11d0(longlong param_1)

{
  return *(undefined4 *)(param_1 + 0x438);
}


=== FUN_1400b11e0 1400b11e0

uint FUN_1400b11e0(longlong param_1)

{
  return *(uint *)(param_1 + 0x108) & 4;
}


=== FUN_1400b11f0 1400b11f0

uint FUN_1400b11f0(longlong param_1)

{
  return *(uint *)(param_1 + 0x108) & 8;
}


=== FUN_1400b1200 1400b1200

undefined4 FUN_1400b1200(longlong param_1)

{
  return *(undefined4 *)(param_1 + 0x108);
}


=== FUN_1400b1210 1400b1210

undefined4 FUN_1400b1210(longlong param_1)

{
  return *(undefined4 *)(param_1 + 0x104);
}


=== FUN_1400b1220 1400b1220

void FUN_1400b1220(longlong param_1,int param_2)

{
                    /* WARNING: Could not recover jumptable at 0x0001400b122f. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  SendMessageW(*(HWND *)(param_1 + 0x40),0x7f,(longlong)param_2,0);
  return;
}


=== FUN_1400b1240 1400b1240

void FUN_1400b1240(longlong param_1,undefined4 param_2)

{
  *(undefined4 *)(param_1 + 0xf0) = param_2;
  return;
}


=== FUN_1400b1250 1400b1250

undefined4 FUN_1400b1250(longlong param_1)

{
  return *(undefined4 *)(param_1 + 0xf0);
}


=== FUN_1400b1260 1400b1260

undefined4 FUN_1400b1260(longlong param_1)

{
  return *(undefined4 *)(param_1 + 0xec);
}


=== FUN_1400b1270 1400b1270

undefined8 FUN_1400b1270(longlong param_1)

{
  return *(undefined8 *)(param_1 + 0x128);
}


=== FUN_1400b1280 1400b1280

undefined4 FUN_1400b1280(longlong param_1)

{
  return *(undefined4 *)(param_1 + 0x100);
}


=== FUN_1400b1290 1400b1290

bool FUN_1400b1290(longlong *param_1,longlong *param_2)

{
  uint uVar1;
  uint uVar2;
  
  uVar1 = (**(code **)(*param_1 + 0x330))();
  uVar2 = (**(code **)(*param_2 + 0x328))(param_2);
  return (uVar1 & uVar2) != 0;
}


=== FUN_1400b12d0 1400b12d0

undefined8 FUN_1400b12d0(longlong *param_1,longlong param_2)

{
  int iVar1;
  
  if ((param_2 == 0) || (iVar1 = FUN_140133964(param_2,&PTR_s_CDockablePane_1403f06c0), iVar1 == 0))
  {
    return 0;
  }
  iVar1 = (**(code **)(*param_1 + 0x2d0))(param_1);
  if ((iVar1 == 0) && (iVar1 = (**(code **)(*param_1 + 0x350))(param_1), iVar1 == 0)) {
    return 0;
  }
  return 1;
}


=== FUN_1400b1330 1400b1330

void FUN_1400b1330(longlong *param_1)

{
                    /* WARNING: Could not recover jumptable at 0x0001400b1333. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (**(code **)(*param_1 + 0x398))();
  return;
}


=== FUN_1400b1340 1400b1340

bool FUN_1400b1340(longlong *param_1)

{
  int iVar1;
  
  iVar1 = (**(code **)(*param_1 + 0x2d0))();
  return iVar1 == 0;
}


=== FUN_1400b1360 1400b1360

uint FUN_1400b1360(longlong *param_1)

{
  uint uVar1;
  
  uVar1 = (**(code **)(*param_1 + 0x328))();
  return uVar1 & 0xa000;
}


=== FUN_1400b1380 1400b1380

undefined ** FUN_1400b1380(void)

{
  return &PTR_s_CPaneNoteFilter_140390b28;
}


=== FUN_1400b1390 1400b1390

CDockablePane * FUN_1400b1390(CDockablePane *param_1,ulonglong param_2)

{
  *(undefined ***)param_1 = CPaneNoteFilter::vftable;
  FUN_140102cc4(param_1 + 0x4e0);
  CDockablePane::~CDockablePane(param_1);
  if ((param_2 & 1) != 0) {
    if ((param_2 & 4) == 0) {
      FUN_1400f3180();
      return param_1;
    }
    _guard_check_icall(param_1,0x5e8);
  }
  return param_1;
}


=== FUN_1400b1400 1400b1400

undefined ** FUN_1400b1400(void)

{
  return &PTR_FUN_140390328;
}


=== FUN_1400b1410 1400b1410

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400b1410(longlong param_1)

{
  CListCtrl *this;
  undefined8 uVar1;
  undefined8 *puVar2;
  HWND hwnd;
  int iVar3;
  int iVar4;
  int *piVar5;
  int *piVar6;
  undefined1 auStackY_88 [32];
  undefined1 local_48 [8];
  tagRECT local_40;
  ulonglong local_30;
  
  local_30 = DAT_1403f19c0 ^ (ulonglong)auStackY_88;
  uVar1 = FUN_14014aeb4();
  if ((int)uVar1 != -1) {
    local_40.left = 0;
    local_40.top = 0;
    local_40.right = 0;
    local_40.bottom = 0;
    GetClientRect(*(HWND *)(param_1 + 0x40),&local_40);
    this = (CListCtrl *)(param_1 + 0x4e0);
    FUN_140103128(this,0x10004405,&local_40);
    CListCtrl::InsertColumn(this,0,L"",0,-1,-1);
    SendMessageW(*(HWND *)(param_1 + 0x520),0x101e,0,
                 (ulonglong)(ushort)((short)local_40.right - (short)local_40.left));
    iVar3 = 0;
    hwnd = (HWND)0x0;
    if (this != (CListCtrl *)0x0) {
      hwnd = *(HWND *)(param_1 + 0x520);
    }
    SetWindowTheme(hwnd,L"DarkMode_Explorer",(LPCWSTR)0x0);
    puVar2 = (undefined8 *)FUN_14010b350(local_48);
    *(undefined8 *)(param_1 + 0x5d4) = *puVar2;
    puVar2 = (undefined8 *)FUN_14010b334(local_48);
    piVar5 = &DAT_1403f26e0;
    iVar4 = 0;
    piVar6 = &DAT_1403f26e0;
    *(undefined8 *)(param_1 + 0x5dc) = *puVar2;
    do {
      CListCtrl::InsertItem(this,7,iVar4,*(wchar_t **)(piVar6 + 2),0,0,0,(longlong)*piVar6);
      iVar4 = iVar4 + 1;
      piVar6 = piVar6 + 6;
    } while (piVar6 != (int *)&DAT_1403f2818);
    if (*(longlong *)(param_1 + 0x5c8) != 0) {
      do {
        CListCtrl::SetCheck(this,iVar3,
                            (uint)*(byte *)((longlong)*piVar5 + *(longlong *)(param_1 + 0x5c8)));
        iVar3 = iVar3 + 1;
        piVar5 = piVar5 + 6;
      } while (piVar5 != (int *)&DAT_1403f2818);
    }
    uVar1 = 0;
    *(undefined1 *)(param_1 + 0x5d0) = 1;
  }
  return uVar1;
}


=== FUN_1400b15f0 1400b15f0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400b15f0(longlong param_1)

{
  undefined1 auStack_58 [32];
  int local_38;
  undefined4 local_30;
  tagRECT local_28;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_58;
  FUN_140154984();
  local_28.left = 0;
  local_28.top = 0;
  local_28.right = 0;
  local_28.bottom = 0;
  GetClientRect(*(HWND *)(param_1 + 0x40),&local_28);
  local_38 = local_28.bottom - local_28.top;
  local_30 = 1;
  FUN_1400feba4(param_1 + 0x4e0,(ulonglong)(uint)local_28.left,local_28.top,
                local_28.right - local_28.left);
  SendMessageW(*(HWND *)(param_1 + 0x520),0x101e,0,
               (ulonglong)(ushort)((short)local_28.right - (short)local_28.left));
  return;
}


=== FUN_1400b1690 1400b1690

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400b1690(longlong param_1,undefined8 param_2,longlong *param_3,undefined8 *param_4)

{
  int iVar1;
  int iVar2;
  undefined8 uVar3;
  longlong *plVar4;
  longlong lVar5;
  int iVar6;
  int *piVar7;
  undefined1 auStack_78 [32];
  longlong local_58;
  longlong local_50;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_78;
  if (param_1 + 0x4e0 == 0) {
    lVar5 = 0;
  }
  else {
    lVar5 = *(longlong *)(param_1 + 0x520);
  }
  if (*param_3 == lVar5) {
    iVar6 = (int)param_3[2];
    if (iVar6 == -0xc) {
      uVar3 = FUN_1400b1840(param_1,param_3);
      *param_4 = uVar3;
      return 1;
    }
    if (iVar6 == -0x65) {
      if ((*(char *)(param_1 + 0x5d0) != '\0') && (*(longlong *)(param_1 + 0x5c8) != 0)) {
        iVar6 = 0;
        piVar7 = &DAT_1403f26e0;
        do {
          iVar2 = FUN_14014679c(param_1 + 0x4e0,iVar6);
          iVar1 = *piVar7;
          iVar6 = iVar6 + 1;
          piVar7 = piVar7 + 6;
          *(bool *)((longlong)iVar1 + *(longlong *)(param_1 + 0x5c8)) = iVar2 == 1;
        } while (piVar7 != (int *)&DAT_1403f2818);
        local_50 = FUN_140160e1c(&DAT_140406500);
        lVar5 = local_58;
        while (local_58 = lVar5, local_50 != 0) {
          uVar3 = FUN_140160e3c(&DAT_140406500,&local_50);
          plVar4 = (longlong *)FUN_1401338c4(&PTR_s_CDocTemplate_1402fd058,uVar3);
          lVar5 = local_58;
          if (plVar4 != (longlong *)0x0) {
            local_58 = (**(code **)(*plVar4 + 0xa8))(plVar4);
            while (lVar5 = 0, local_58 != 0) {
              lVar5 = (**(code **)(*plVar4 + 0xb0))(plVar4,&local_58);
              if (lVar5 != 0) {
                FUN_1401643b8(lVar5,0,0,0);
              }
            }
          }
        }
      }
      *param_4 = 0;
      return 1;
    }
    if ((iVar6 == -2) || (iVar6 == -3)) {
      uVar3 = FUN_1400b1bc0(param_1,param_3);
      *param_4 = uVar3;
      return 1;
    }
  }
  uVar3 = FUN_1400f7754();
  return uVar3;
}


=== FUN_1400b1840 1400b1840

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400b1840(longlong param_1,longlong param_2)

{
  int iVar1;
  int iVar2;
  undefined4 uVar3;
  undefined8 uVar4;
  CDC *this;
  LRESULT LVar5;
  CPen *pCVar6;
  undefined ***pppuVar7;
  byte bVar8;
  int iVar9;
  undefined1 auStack_238 [32];
  undefined4 local_218;
  undefined4 local_210;
  undefined8 *local_208;
  undefined1 local_200;
  undefined8 local_1f8;
  undefined8 uStack_1f0;
  undefined4 local_1e8;
  int iStack_1e4;
  undefined8 uStack_1e0;
  undefined8 local_1d8;
  undefined1 *puStack_1d0;
  undefined8 local_1c8;
  undefined8 uStack_1c0;
  undefined8 local_1b8;
  undefined8 uStack_1b0;
  undefined8 local_1a8;
  undefined8 uStack_1a0;
  undefined8 local_198;
  undefined **local_188;
  HBRUSH pHStack_180;
  undefined8 local_178;
  undefined8 uStack_170;
  int local_168;
  undefined4 uStack_164;
  int iStack_160;
  undefined4 uStack_15c;
  undefined1 local_158 [256];
  ulonglong local_58;
  
  local_58 = DAT_1403f19c0 ^ (ulonglong)auStack_238;
  if (*(int *)(param_2 + 0x18) == 1) {
    uVar4 = FUN_1400fd150(*(undefined8 *)(param_2 + 0x20));
    FUN_140144418(uVar4,param_2 + 0x28,0x1f1f1f);
    uVar4 = 0x20;
  }
  else if (*(int *)(param_2 + 0x18) == 0x10001) {
    this = (CDC *)FUN_1400fd150(*(undefined8 *)(param_2 + 0x20));
    uStack_1e0 = 0;
    uStack_1c0 = 0;
    local_1b8 = 0;
    uStack_1b0 = 0;
    local_1a8 = 0;
    uStack_1a0 = 0;
    local_198 = 0;
    iStack_1e4 = *(int *)(param_2 + 0x38);
    local_1e8 = 0xb;
    local_1d8 = 0xffffffff;
    puStack_1d0 = local_158;
    local_1c8 = 0x80;
    if (0 < *(int *)(param_2 + 0x34) - *(int *)(param_2 + 0x2c)) {
      LVar5 = SendMessageW(*(HWND *)(param_1 + 0x520),0x104b,0,(LPARAM)&local_1e8);
      if ((int)LVar5 != 0) {
        iVar2 = FUN_14014679c(param_1 + 0x4e0,iStack_1e4);
        iVar1 = *(int *)(param_2 + 0x28) +
                (*(int *)(param_1 + 0x5dc) - *(int *)(param_1 + 0x5d4)) / 2;
        local_1f8 = CONCAT44(local_1f8._4_4_,
                             ((*(int *)(param_2 + 0x2c) - *(int *)(param_1 + 0x5d8)) +
                             *(int *)(param_2 + 0x34)) / 2);
        _local_168 = CONCAT44((int)((ulonglong)*(undefined8 *)(param_2 + 0x28) >> 0x20),
                              *(int *)(param_2 + 0x28) + 5 + *(int *)(param_1 + 0x5dc));
        iStack_160 = (int)*(undefined8 *)(param_2 + 0x30);
        _iStack_160 = CONCAT44((int)((ulonglong)*(undefined8 *)(param_2 + 0x30) >> 0x20),
                               iStack_160 + -5);
        bVar8 = -(iVar2 != 0) & 2;
        if ((bVar8 == 1) || (uVar4 = 0x1f1f1f, bVar8 == 2)) {
          uVar4 = 0x3d3d3d;
        }
        if (iStack_1e4 == 0) {
          local_178 = (undefined **)0x0;
          uStack_170 = (HBRUSH)0x0;
          FUN_1400fc180(&local_178,uVar4);
          FillRect(*(HDC *)(this + 8),(RECT *)(param_2 + 0x28),uStack_170);
          local_188 = (undefined **)0x0;
          pHStack_180 = (HBRUSH)0x0;
          uVar3 = 0x1f1f1f;
          if (iVar2 == 0) {
            uVar3 = 0x424242;
          }
          FUN_1400fc294(&local_188,0,1,uVar3);
          pCVar6 = CDC::SelectObject(this,(CPen *)&local_188);
          CDC::MoveTo(this,(int)&local_1f8,*(int *)(param_2 + 0x28));
          CDC::LineTo(this,*(int *)(param_2 + 0x30) + -1,*(int *)(param_2 + 0x34) + -1);
          CDC::SelectObject(this,pCVar6);
          (**(code **)(*(longlong *)this + 0x60))(this,0xd6d6d6);
          local_188 = CPen::vftable;
          FUN_140006010(&local_188);
          local_178 = CBrush::vftable;
          pppuVar7 = (undefined ***)&local_178;
        }
        else {
          local_188 = (undefined **)0x0;
          pHStack_180 = (HBRUSH)0x0;
          FUN_1400fc180(&local_188,uVar4);
          FillRect(*(HDC *)(this + 8),(RECT *)(param_2 + 0x28),pHStack_180);
          uVar4 = FUN_140146af8();
          uVar3 = FUN_140146ac4(uVar4,*(undefined4 *)(&DAT_1403f26f0 + (longlong)iStack_1e4 * 0x18),
                                0);
          iVar2 = (int)local_1f8;
          iVar9 = *(int *)(param_1 + 0x5d8) + (int)local_1f8;
          local_1f8 = 0;
          uStack_1f0 = 0;
          local_178 = (undefined **)CONCAT44(iVar2,iVar1);
          uStack_170 = (HBRUSH)CONCAT44(iVar9,*(int *)(param_1 + 0x5d4) + iVar1);
          local_200 = 0xff;
          local_208 = &local_1f8;
          local_210 = 0;
          local_218 = 0;
          FUN_14015cd38(&DAT_1404025e0,this,&local_178,uVar3);
          (**(code **)(*(longlong *)this + 0x60))(this,0xd6d6d6);
          local_188 = CBrush::vftable;
          pppuVar7 = &local_188;
        }
        FUN_140006010(pppuVar7);
        FUN_1400fd918(this,1);
        local_218 = 0x8824;
        (**(code **)(*(longlong *)this + 0xd0))(this,puStack_1d0,0xffffffff,&local_168);
      }
    }
    uVar4 = 4;
  }
  else {
    uVar4 = 0;
  }
  return uVar4;
}


=== FUN_1400b1bc0 1400b1bc0

undefined8 FUN_1400b1bc0(longlong param_1,longlong param_2)

{
  int iVar1;
  LRESULT LVar2;
  uint uVar3;
  int iVar4;
  
  if (*(int *)(param_2 + 0x18) == 0) {
    iVar1 = FUN_14014679c(param_1 + 0x4e0);
    *(undefined1 *)(param_1 + 0x5d0) = 0;
    iVar4 = 1;
    LVar2 = SendMessageW(*(HWND *)(param_1 + 0x520),0x1004,0,0);
    if ((int)LVar2 < 2) {
      *(undefined1 *)(param_1 + 0x5d0) = 1;
      uVar3 = (uint)(iVar1 == 0);
      iVar4 = 0;
    }
    else {
      uVar3 = (uint)(iVar1 == 0);
      do {
        CListCtrl::SetCheck((CListCtrl *)(param_1 + 0x4e0),iVar4,(uint)(iVar1 == 0));
        iVar4 = iVar4 + 1;
        LVar2 = SendMessageW(*(HWND *)(param_1 + 0x520),0x1004,0,0);
      } while (iVar4 < (int)LVar2);
      *(undefined1 *)(param_1 + 0x5d0) = 1;
      iVar4 = 0;
    }
  }
  else {
    if (*(int *)(param_2 + 0x18) < 1) {
      return 0;
    }
    iVar1 = FUN_14014679c(param_1 + 0x4e0);
    *(undefined1 *)(param_1 + 0x5d0) = 0;
    if (iVar1 != 0) {
      CListCtrl::SetCheck((CListCtrl *)(param_1 + 0x4e0),0,0);
    }
    *(undefined1 *)(param_1 + 0x5d0) = 1;
    iVar4 = *(int *)(param_2 + 0x18);
    uVar3 = (uint)(iVar1 == 0);
  }
  CListCtrl::SetCheck((CListCtrl *)(param_1 + 0x4e0),iVar4,uVar3);
  return 0;
}


=== FUN_1400b1d10 1400b1d10

undefined ** FUN_1400b1d10(void)

{
  return &PTR_s_CPaneProofread_1403915c0;
}


=== FUN_1400b1d20 1400b1d20

undefined8 FUN_1400b1d20(void)

{
  return 0x140391548;
}


=== FUN_1400b1d30 1400b1d30

CDockablePane * FUN_1400b1d30(CDockablePane *param_1,ulonglong param_2)

{
  *(undefined ***)param_1 = CPaneProofread::vftable;
  *(undefined ***)(param_1 + 0x4e8) = CDarkListCtrl::vftable;
  *(undefined ***)(param_1 + 0x5d0) = CDarkHeaderCtrl::vftable;
  FUN_140102c58();
  FUN_140102cc4(param_1 + 0x4e8);
  CDockablePane::~CDockablePane(param_1);
  if ((param_2 & 1) != 0) {
    if ((param_2 & 4) == 0) {
      FUN_1400f3180();
      return param_1;
    }
    _guard_check_icall(param_1,0x6c0);
  }
  return param_1;
}


=== FUN_1400b1dd0 1400b1dd0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 FUN_1400b1dd0(longlong param_1)

{
  int *piVar1;
  CListCtrl *this;
  int iVar2;
  uint uVar3;
  undefined8 uVar4;
  ulonglong uVar5;
  undefined8 *puVar6;
  HWND hwnd;
  undefined4 extraout_XMM0_Da;
  float fVar7;
  float fVar8;
  undefined1 auStackY_68 [32];
  longlong local_38;
  tagRECT local_30;
  ulonglong local_20;
  
  local_20 = DAT_1403f19c0 ^ (ulonglong)auStackY_68;
  uVar4 = FUN_14014aeb4();
  if ((int)uVar4 != -1) {
    hwnd = (HWND)0x0;
    uVar4 = 0;
    if (param_1 != 0) {
      uVar4 = *(undefined8 *)(param_1 + 0x40);
    }
    uVar3 = GetDpiForWindow(uVar4);
    fVar8 = (float)((double)uVar3 / _DAT_140398700);
    local_30.left = 0;
    local_30.top = 0;
    local_30.right = 0;
    local_30.bottom = 0;
    GetClientRect(*(HWND *)(param_1 + 0x40),&local_30);
    this = (CListCtrl *)(param_1 + 0x4e8);
    FUN_140103128(this,0x1000000d,&local_30,param_1);
    uVar5 = SendMessageW(*(HWND *)(param_1 + 0x528),0x1037,0,0);
    SendMessageW(*(HWND *)(param_1 + 0x528),0x1036,0,uVar5 & 0xffffffff | 0x20);
    if (this != (CListCtrl *)0x0) {
      hwnd = *(HWND *)(param_1 + 0x528);
    }
    SetWindowTheme(hwnd,L"DarkMode_Explorer",(LPCWSTR)0x0);
    puVar6 = (undefined8 *)FUN_1400c0ae0(extraout_XMM0_Da,&local_38,0x184);
    CListCtrl::InsertColumn(this,0,(wchar_t *)*puVar6,1,(int)(fVar8 * DAT_1403987b8),-1);
    LOCK();
    piVar1 = (int *)(local_38 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_38 + -0x18) + 8))();
    }
    puVar6 = (undefined8 *)FUN_1400c0ae0();
    CListCtrl::InsertColumn(this,1,(wchar_t *)*puVar6,0,(int)(fVar8 * _DAT_1403987c0),-1);
    LOCK();
    piVar1 = (int *)(local_38 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_38 + -0x18) + 8))();
    }
    puVar6 = (undefined8 *)FUN_1400c0ae0();
    fVar7 = fVar8 * _DAT_1403987ac;
    CListCtrl::InsertColumn(this,2,(wchar_t *)*puVar6,1,(int)fVar7,-1);
    LOCK();
    piVar1 = (int *)(local_38 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_38 + -0x18) + 8))();
    }
    puVar6 = (undefined8 *)FUN_1400c0ae0();
    CListCtrl::InsertColumn(this,3,(wchar_t *)*puVar6,1,(int)fVar7,-1);
    LOCK();
    piVar1 = (int *)(local_38 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_38 + -0x18) + 8))();
    }
    puVar6 = (undefined8 *)FUN_1400c0ae0();
    CListCtrl::InsertColumn(this,4,(wchar_t *)*puVar6,0,(int)(fVar8 * _DAT_1403987f8),-1);
    LOCK();
    piVar1 = (int *)(local_38 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_38 + -0x18) + 8))();
    }
    uVar4 = 0;
  }
  return uVar4;
}


=== FUN_1400b20a0 1400b20a0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400b20a0(longlong param_1)

{
  undefined1 auStack_58 [32];
  int local_38;
  undefined4 local_30;
  tagRECT local_28;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_58;
  FUN_140154984();
  local_28.left = 0;
  local_28.top = 0;
  local_28.right = 0;
  local_28.bottom = 0;
  GetClientRect(*(HWND *)(param_1 + 0x40),&local_28);
  local_38 = local_28.bottom - local_28.top;
  local_30 = 1;
  FUN_1400feba4(param_1 + 0x4e8,(ulonglong)(uint)local_28.left,local_28.top,
                local_28.right - local_28.left);
  return;
}


=== FUN_1400b2120 1400b2120

undefined8 FUN_1400b2120(longlong param_1,undefined8 param_2,longlong *param_3,undefined8 *param_4)

{
  longlong lVar1;
  undefined8 uVar2;
  
  lVar1 = 0;
  if (param_1 != -0x4e8) {
    lVar1 = *(longlong *)(param_1 + 0x528);
  }
  if ((*param_3 == lVar1) && ((int)param_3[2] == -3)) {
    uVar2 = FUN_1400b2170();
    *param_4 = uVar2;
    return 1;
  }
  uVar2 = FUN_1400f7754();
  return uVar2;
}


=== FUN_1400b2170 1400b2170

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400b2170(longlong param_1)

{
  int *piVar1;
  longlong lVar2;
  longlong lVar3;
  int iVar4;
  undefined4 uVar5;
  longlong *plVar6;
  HWND pHVar7;
  CWnd *pCVar8;
  CWnd *pCVar9;
  longlong lVar10;
  CWnd *pCVar11;
  undefined1 auStack_68 [32];
  undefined8 local_48;
  undefined8 uStack_40;
  longlong local_38;
  tagPOINT local_30;
  byte local_28;
  int local_24;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  GetCursorPos(&local_30);
  ScreenToClient(*(HWND *)(param_1 + 0x40),&local_30);
  SendMessageW(*(HWND *)(param_1 + 0x528),0x1012,0,(LPARAM)&local_30);
  if ((((local_28 & 1) != 0) || (local_24 < 0)) ||
     ((ulonglong)
      ((*(longlong *)(*(longlong *)(param_1 + 0x4e0) + 0x1f0) -
       *(longlong *)(*(longlong *)(param_1 + 0x4e0) + 0x1e8)) / 0x18) <=
      (ulonglong)(longlong)local_24)) {
    return 1;
  }
  plVar6 = (longlong *)FUN_14010423c();
  if (plVar6 != (longlong *)0x0) {
    (**(code **)(*plVar6 + 0xe8))(plVar6);
  }
  pHVar7 = GetFocus();
  pCVar8 = CWnd::FromHandle(pHVar7);
  pCVar11 = (CWnd *)0x0;
  local_38 = (**(code **)(**(longlong **)(param_1 + 0x4e0) + 0xd0))();
  if (local_38 != 0) {
    do {
      pCVar9 = (CWnd *)(**(code **)(**(longlong **)(param_1 + 0x4e0) + 0xd8))
                                 (*(longlong **)(param_1 + 0x4e0),&local_38);
      iVar4 = FUN_140133964(pCVar9,&PTR_s_CMargreteView_140393b70);
      if ((iVar4 != 0) && ((pCVar9 == pCVar8 || (pCVar11 == (CWnd *)0x0)))) {
        pCVar11 = pCVar9;
      }
    } while (local_38 != 0);
    if (pCVar11 != (CWnd *)0x0) {
      lVar2 = *(longlong *)(pCVar11 + 0xf8);
      if (*(longlong *)(lVar2 + 0xf0) != *(longlong *)(lVar2 + 0xf8)) {
        FUN_140020260();
        *(undefined8 *)(lVar2 + 0xf8) = *(undefined8 *)(lVar2 + 0xf0);
      }
      lVar10 = (longlong)local_24;
      lVar2 = *(longlong *)(*(longlong *)(param_1 + 0x4e0) + 0x1e8);
      lVar3 = *(longlong *)(lVar2 + 8 + lVar10 * 0x18);
      if (lVar3 != 0) {
        LOCK();
        piVar1 = (int *)(lVar3 + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      local_48 = *(undefined8 *)(lVar2 + lVar10 * 0x18);
      uStack_40 = *(undefined8 *)(lVar2 + 8 + lVar10 * 0x18);
      FUN_1400dc970(pCVar11,&local_48,0);
      FUN_1400fed54(pCVar11);
      uVar5 = FUN_14004ab60(*(undefined8 *)(*(longlong *)(param_1 + 0x4e0) + 0x180),
                            *(longlong *)(*(longlong *)(param_1 + 0x4e0) + 0x1e8) +
                            (longlong)local_24 * 0x18);
      FUN_1400e2d10(pCVar11,uVar5);
    }
  }
  return 1;
}


=== FUN_1400b23c0 1400b23c0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400b23c0(longlong param_1)

{
  int *piVar1;
  int iVar2;
  longlong *plVar3;
  wchar_t *pwVar4;
  longlong *plVar5;
  wchar_t *pwVar6;
  longlong lVar7;
  ulonglong uVar8;
  wchar_t *pwVar9;
  undefined4 *puVar10;
  undefined4 uVar11;
  undefined8 *puVar12;
  uint uVar13;
  byte *pbVar14;
  undefined8 extraout_XMM0_Qa;
  undefined8 extraout_XMM0_Qa_00;
  undefined8 extraout_XMM0_Qa_01;
  undefined8 extraout_XMM0_Qa_02;
  undefined8 extraout_XMM0_Qa_03;
  undefined8 extraout_XMM0_Qa_04;
  undefined8 extraout_XMM0_Qa_05;
  undefined8 extraout_XMM0_Qa_06;
  undefined8 extraout_XMM0_Qa_07;
  undefined8 extraout_XMM0_Qa_08;
  undefined8 extraout_XMM0_Qa_09;
  undefined8 extraout_XMM0_Qa_10;
  undefined8 extraout_XMM0_Qa_11;
  undefined8 extraout_XMM0_Qa_12;
  undefined8 extraout_XMM0_Qa_13;
  undefined8 extraout_XMM0_Qa_14;
  undefined8 extraout_XMM0_Qa_15;
  undefined8 extraout_XMM0_Qa_16;
  undefined8 extraout_XMM0_Qa_17;
  undefined8 extraout_XMM0_Qa_18;
  undefined8 extraout_XMM0_Qa_19;
  undefined1 auStack_388 [32];
  undefined4 local_368;
  uint local_358;
  int local_350;
  undefined4 local_34c;
  longlong local_348;
  longlong local_340;
  longlong local_338;
  longlong local_330;
  longlong local_328;
  longlong local_320;
  longlong local_318;
  longlong local_310;
  longlong local_308;
  longlong local_300;
  longlong local_2f8;
  longlong local_2f0;
  longlong local_2e8;
  longlong local_2e0;
  longlong local_2d8;
  longlong local_2d0;
  longlong local_2c8;
  longlong local_2c0;
  longlong local_2b8;
  longlong local_2b0;
  longlong local_2a8;
  longlong local_2a0;
  undefined8 *local_298;
  undefined4 local_288 [2];
  longlong local_280;
  undefined4 local_278;
  longlong local_270;
  undefined4 local_268;
  longlong local_260;
  undefined4 local_258;
  longlong local_250;
  undefined4 local_248;
  longlong local_240;
  undefined4 local_238;
  longlong local_230;
  undefined4 local_228;
  longlong local_220;
  undefined4 local_218;
  longlong local_210;
  undefined4 local_208;
  longlong local_200;
  undefined4 local_1f8;
  longlong local_1f0;
  undefined4 local_1e8;
  longlong local_1e0;
  undefined4 local_1d8;
  longlong local_1d0;
  undefined4 local_1c8;
  longlong local_1c0;
  undefined4 local_1b8;
  longlong local_1b0;
  undefined4 local_1a8;
  longlong local_1a0;
  undefined4 local_198;
  longlong local_190;
  undefined4 local_188;
  longlong local_180;
  undefined4 local_178;
  longlong local_170;
  undefined4 local_168;
  longlong local_160;
  undefined4 local_158;
  longlong local_150;
  undefined4 local_148;
  longlong local_140;
  undefined4 local_138;
  longlong local_130;
  undefined4 local_128 [4];
  undefined4 local_118;
  undefined8 local_114;
  undefined8 uStack_10c;
  undefined4 local_104;
  undefined8 uStack_100;
  undefined4 uStack_f8;
  undefined8 local_f4;
  undefined8 uStack_ec;
  undefined8 local_e4;
  undefined8 uStack_dc;
  undefined8 local_d4;
  undefined8 uStack_cc;
  undefined4 local_c4;
  wchar_t *local_b8;
  longlong local_b0;
  longlong *plStack_a8;
  ulonglong local_98;
  longlong lStack_90;
  undefined8 local_88;
  longlong alStack_80 [5];
  undefined1 local_58 [32];
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_388;
  SendMessageW(*(HWND *)(param_1 + 0x528),0x1009,0,0);
  if (*(longlong *)(param_1 + 0x4e0) != 0) {
    local_114 = 0;
    uStack_10c = 0;
    local_104 = 0;
    uStack_100._0_4_ = 0;
    uStack_100._4_4_ = 0;
    uStack_f8 = 0;
    local_f4 = 0;
    uStack_ec = 0;
    local_e4 = 0;
    uStack_dc = 0;
    local_d4 = 0;
    uStack_cc = 0;
    local_c4 = 0;
    local_118 = 1;
    local_98 = 0;
    lStack_90 = 0;
    local_88 = 0;
    alStack_80[0] = 0;
    alStack_80[1] = 0;
    alStack_80[2] = 0;
    alStack_80[3] = 0;
    alStack_80[4] = 0;
    plVar3 = (longlong *)FUN_1400c0ae0();
    local_288[0] = 1;
    local_280 = FUN_140008cf0(*plVar3 + -0x18);
    local_280 = local_280 + 0x18;
    plVar3 = (longlong *)FUN_1400c0ae0(extraout_XMM0_Qa,&local_2a8,0x1f8);
    local_278 = 2;
    local_270 = FUN_140008cf0(*plVar3 + -0x18);
    local_270 = local_270 + 0x18;
    plVar3 = (longlong *)FUN_1400c0ae0(extraout_XMM0_Qa_00,&local_2b0,0x1f9);
    local_268 = 3;
    local_260 = FUN_140008cf0(*plVar3 + -0x18);
    local_260 = local_260 + 0x18;
    plVar3 = (longlong *)FUN_1400c0ae0(extraout_XMM0_Qa_01,&local_2b8,0x1fa);
    local_258 = 4;
    local_250 = FUN_140008cf0(*plVar3 + -0x18);
    local_250 = local_250 + 0x18;
    plVar3 = (longlong *)FUN_1400c0ae0(extraout_XMM0_Qa_02,&local_2c0,0x1fb);
    local_248 = 5;
    local_240 = FUN_140008cf0(*plVar3 + -0x18);
    local_240 = local_240 + 0x18;
    plVar3 = (longlong *)FUN_1400c0ae0(extraout_XMM0_Qa_03,&local_2c8,0x18a);
    local_238 = 6;
    local_230 = FUN_140008cf0(*plVar3 + -0x18);
    local_230 = local_230 + 0x18;
    plVar3 = (longlong *)FUN_1400c0ae0(extraout_XMM0_Qa_04,&local_2d0,0x18c);
    local_228 = 7;
    local_220 = FUN_140008cf0(*plVar3 + -0x18);
    local_220 = local_220 + 0x18;
    plVar3 = (longlong *)FUN_1400c0ae0(extraout_XMM0_Qa_05,&local_2d8,0x18e);
    local_218 = 9;
    local_210 = FUN_140008cf0(*plVar3 + -0x18);
    local_210 = local_210 + 0x18;
    plVar3 = (longlong *)FUN_1400c0ae0(extraout_XMM0_Qa_06,&local_2e0,399);
    local_208 = 10;
    local_200 = FUN_140008cf0(*plVar3 + -0x18);
    local_200 = local_200 + 0x18;
    plVar3 = (longlong *)FUN_1400c0ae0(extraout_XMM0_Qa_07,&local_2e8,400);
    local_1f8 = 0xb;
    local_1f0 = FUN_140008cf0(*plVar3 + -0x18);
    local_1f0 = local_1f0 + 0x18;
    plVar3 = (longlong *)FUN_1400c0ae0(extraout_XMM0_Qa_08,&local_2f0,0x191);
    local_1e8 = 0xc;
    local_1e0 = FUN_140008cf0(*plVar3 + -0x18);
    local_1e0 = local_1e0 + 0x18;
    plVar3 = (longlong *)FUN_1400c0ae0(extraout_XMM0_Qa_09,&local_2f8,0x192);
    local_1d8 = 0xd;
    local_1d0 = FUN_140008cf0(*plVar3 + -0x18);
    local_1d0 = local_1d0 + 0x18;
    plVar3 = (longlong *)FUN_1400c0ae0(extraout_XMM0_Qa_10,&local_300,0x193);
    local_1c8 = 0xe;
    local_1c0 = FUN_140008cf0(*plVar3 + -0x18);
    local_1c0 = local_1c0 + 0x18;
    plVar3 = (longlong *)FUN_1400c0ae0(extraout_XMM0_Qa_11,&local_308,0x194);
    local_1b8 = 0xf;
    local_1b0 = FUN_140008cf0(*plVar3 + -0x18);
    local_1b0 = local_1b0 + 0x18;
    plVar3 = (longlong *)FUN_1400c0ae0(extraout_XMM0_Qa_12,&local_310,0x195);
    local_1a8 = 0x10;
    local_1a0 = FUN_140008cf0(*plVar3 + -0x18);
    local_1a0 = local_1a0 + 0x18;
    plVar3 = (longlong *)FUN_1400c0ae0(extraout_XMM0_Qa_13,&local_318,0x1f0);
    local_198 = 0x11;
    local_190 = FUN_140008cf0(*plVar3 + -0x18);
    local_190 = local_190 + 0x18;
    plVar3 = (longlong *)FUN_1400c0ae0(extraout_XMM0_Qa_14,&local_320,0x20b);
    local_188 = 0x12;
    local_180 = FUN_140008cf0(*plVar3 + -0x18);
    local_180 = local_180 + 0x18;
    plVar3 = (longlong *)FUN_1400c0ae0(extraout_XMM0_Qa_15,&local_328,0x23e);
    local_178 = 0x13;
    local_170 = FUN_140008cf0(*plVar3 + -0x18);
    local_170 = local_170 + 0x18;
    plVar3 = (longlong *)FUN_1400c0ae0(extraout_XMM0_Qa_16,&local_330,0x23f);
    local_168 = 0x14;
    local_160 = FUN_140008cf0(*plVar3 + -0x18);
    local_160 = local_160 + 0x18;
    plVar3 = (longlong *)FUN_1400c0ae0(extraout_XMM0_Qa_17,&local_338,0x240);
    local_158 = 0x15;
    local_150 = FUN_140008cf0(*plVar3 + -0x18);
    local_150 = local_150 + 0x18;
    plVar3 = (longlong *)FUN_1400c0ae0(extraout_XMM0_Qa_18,&local_340,0x24e);
    local_148 = 0x16;
    local_140 = FUN_140008cf0(*plVar3 + -0x18);
    local_140 = local_140 + 0x18;
    plVar3 = (longlong *)FUN_1400c0ae0(extraout_XMM0_Qa_19,&local_348,0x251);
    local_138 = 0x17;
    local_130 = FUN_140008cf0(*plVar3 + -0x18);
    local_130 = local_130 + 0x18;
    local_98 = local_98 & 0xffffffff00000000;
    lStack_90 = 0;
    local_88 = 0;
    lStack_90 = FUN_1400f3188(0x20);
    *(longlong *)lStack_90 = lStack_90;
    *(longlong *)(lStack_90 + 8) = lStack_90;
    alStack_80[0] = 0;
    alStack_80[1] = 0;
    alStack_80[2] = 0;
    alStack_80[3] = 7;
    alStack_80[4] = 8;
    local_98 = CONCAT44(local_98._4_4_,0x3f800000);
    FUN_1400b3380(alStack_80,0x10,lStack_90);
    puVar10 = local_288;
    do {
      FUN_1400b3d20(&local_98,&local_b0,puVar10);
      puVar10 = puVar10 + 4;
    } while (puVar10 != local_128);
    _eh_vector_destructor_iterator_(local_288,0x10,0x16,(_func_void_void_ptr *)&LAB_1400a3250);
    LOCK();
    piVar1 = (int *)(local_348 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_348 + -0x18) + 8))();
    }
    LOCK();
    piVar1 = (int *)(local_340 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_340 + -0x18) + 8))();
    }
    LOCK();
    piVar1 = (int *)(local_338 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_338 + -0x18) + 8))();
    }
    LOCK();
    piVar1 = (int *)(local_330 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_330 + -0x18) + 8))();
    }
    LOCK();
    piVar1 = (int *)(local_328 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_328 + -0x18) + 8))();
    }
    LOCK();
    piVar1 = (int *)(local_320 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_320 + -0x18) + 8))();
    }
    LOCK();
    piVar1 = (int *)(local_318 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_318 + -0x18) + 8))();
    }
    LOCK();
    piVar1 = (int *)(local_310 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_310 + -0x18) + 8))();
    }
    LOCK();
    piVar1 = (int *)(local_308 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_308 + -0x18) + 8))();
    }
    LOCK();
    piVar1 = (int *)(local_300 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_300 + -0x18) + 8))();
    }
    LOCK();
    piVar1 = (int *)(local_2f8 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_2f8 + -0x18) + 8))();
    }
    LOCK();
    piVar1 = (int *)(local_2f0 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_2f0 + -0x18) + 8))();
    }
    LOCK();
    piVar1 = (int *)(local_2e8 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_2e8 + -0x18) + 8))();
    }
    LOCK();
    piVar1 = (int *)(local_2e0 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_2e0 + -0x18) + 8))();
    }
    LOCK();
    piVar1 = (int *)(local_2d8 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_2d8 + -0x18) + 8))();
    }
    LOCK();
    piVar1 = (int *)(local_2d0 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_2d0 + -0x18) + 8))();
    }
    LOCK();
    piVar1 = (int *)(local_2c8 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_2c8 + -0x18) + 8))();
    }
    LOCK();
    piVar1 = (int *)(local_2c0 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_2c0 + -0x18) + 8))();
    }
    LOCK();
    piVar1 = (int *)(local_2b8 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_2b8 + -0x18) + 8))();
    }
    LOCK();
    piVar1 = (int *)(local_2b0 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_2b0 + -0x18) + 8))();
    }
    LOCK();
    piVar1 = (int *)(local_2a8 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_2a8 + -0x18) + 8))();
    }
    LOCK();
    piVar1 = (int *)(local_2a0 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_2a0 + -0x18) + 8))();
    }
    uVar13 = 0;
    local_358 = 0;
    puVar12 = *(undefined8 **)(*(longlong *)(param_1 + 0x4e0) + 0x1e8);
    local_298 = *(undefined8 **)(*(longlong *)(param_1 + 0x4e0) + 0x1f0);
    if (puVar12 != local_298) {
      pbVar14 = (byte *)((longlong)puVar12 + 0x12);
      do {
        local_b0 = 0;
        plStack_a8 = (longlong *)0x0;
        local_368 = 0;
        local_b0 = FUN_1402cebe8(*puVar12,0,&ChuniChartObject::RTTI_Type_Descriptor,
                                 &ChuniNote::RTTI_Type_Descriptor);
        if (local_b0 == 0) {
          local_b0 = 0;
          plStack_a8 = (longlong *)0x0;
        }
        else {
          if (*(longlong *)(pbVar14 + -10) != 0) {
            LOCK();
            piVar1 = (int *)(*(longlong *)(pbVar14 + -10) + 8);
            *piVar1 = *piVar1 + 1;
            UNLOCK();
          }
          plStack_a8 = *(longlong **)(pbVar14 + -10);
        }
        plVar3 = plStack_a8;
        lVar7 = local_b0;
        if (local_b0 != 0) {
          FUN_140048df0(*(undefined8 *)(*(longlong *)(param_1 + 0x4e0) + 0x180),&local_350,
                        *(undefined4 *)(local_b0 + 0x4c));
          local_368 = local_34c;
          FUN_140004260(local_58,0x10,L"%d\' %d",local_350 + 1);
          local_114 = (ulonglong)uVar13;
          uStack_100 = local_58;
          SendMessageW(*(HWND *)(param_1 + 0x528),0x104d,0,(LPARAM)&local_118);
          FUN_140004260(local_58,0x10,&DAT_14034d018,*(undefined4 *)(lVar7 + 0x38));
          local_114 = CONCAT44(2,(undefined4)local_114);
          uStack_100 = local_58;
          SendMessageW(*(HWND *)(param_1 + 0x528),0x104c,0,(LPARAM)&local_118);
          FUN_140004260(local_58,0x10,&DAT_14034d018,*(undefined4 *)(lVar7 + 0x3c));
          local_114 = CONCAT44(3,(undefined4)local_114);
          uStack_100 = local_58;
          SendMessageW(*(HWND *)(param_1 + 0x528),0x104c,0,(LPARAM)&local_118);
          local_114 = CONCAT44(1,(undefined4)local_114);
          switch(*(undefined4 *)(lVar7 + 0x24)) {
          case 1:
            pwVar4 = L"TAP";
            break;
          case 2:
            pwVar4 = L"ExTAP";
            break;
          case 3:
            pwVar4 = L"FLICK";
            break;
          case 4:
            pwVar4 = L"DAMAGE";
            break;
          case 5:
            if (*(int *)(lVar7 + 0x28) == 1) {
              pwVar4 = L"HOLD BGN";
            }
            else if (*(int *)(lVar7 + 0x28) == 5) {
              pwVar4 = L"HOLD END";
            }
            else {
              pwVar4 = L"HOLD ???";
            }
            break;
          case 6:
            iVar2 = *(int *)(lVar7 + 0x28);
            if (iVar2 == 1) {
              pwVar4 = L"SLIDE BGN";
            }
            else if (iVar2 == 2) {
              pwVar4 = L"SLIDE STP";
            }
            else if (iVar2 == 3) {
              pwVar4 = L"SLIDE CTR";
            }
            else if (iVar2 == 4) {
              pwVar4 = L"SLIDE CRV";
            }
            else if (iVar2 == 5) {
              pwVar4 = L"SLIDE END";
            }
            else {
              pwVar4 = L"SLIDE ???";
            }
            break;
          case 7:
            pwVar4 = L"AIR";
            break;
          case 8:
            iVar2 = *(int *)(lVar7 + 0x28);
            if (iVar2 == 1) {
              pwVar4 = L"A-HOLD BGN";
            }
            else if (iVar2 == 2) {
              pwVar4 = L"A-HOLD ACT";
            }
            else if ((iVar2 == 5) || (iVar2 == 6)) {
              pwVar4 = L"A-HOLD END";
            }
            else {
              pwVar4 = L"A-HOLD ???";
            }
            break;
          case 9:
            iVar2 = *(int *)(lVar7 + 0x28);
            if (iVar2 == 1) {
              pwVar4 = L"A-SLIDE BGN";
            }
            else if (iVar2 == 2) {
              pwVar4 = L"A-SLIDE ACT";
            }
            else if (iVar2 == 3) {
              pwVar4 = L"A-SLIDE CTR";
            }
            else if ((iVar2 == 5) || (iVar2 == 6)) {
              pwVar4 = L"A-SLIDE END";
            }
            else {
              pwVar4 = L"A-SLIDE ???";
            }
            break;
          case 10:
            iVar2 = *(int *)(lVar7 + 0x28);
            if (iVar2 == 1) {
              pwVar4 = L"A-CRUSH BGN";
            }
            else if (iVar2 == 2) {
              pwVar4 = L"A-CRUSH STP";
            }
            else if (iVar2 == 3) {
              pwVar4 = L"A-CRUSH ACT";
            }
            else if (iVar2 == 5) {
              pwVar4 = L"A-CRUSH END";
            }
            else {
              pwVar4 = L"A-CRUSH ???";
            }
            break;
          default:
            pwVar4 = L"???";
          }
          uStack_100._0_4_ = SUB84(pwVar4,0);
          uStack_100._4_4_ = (undefined4)((ulonglong)pwVar4 >> 0x20);
          SendMessageW(*(HWND *)(param_1 + 0x528),0x104c,0,(LPARAM)&local_118);
          local_114 = CONCAT44(4,(undefined4)local_114);
          plVar5 = (longlong *)FUN_140101490();
          if (plVar5 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
            FUN_140005e10(0x80004005);
          }
          pwVar6 = (wchar_t *)(**(code **)(*plVar5 + 0x18))(plVar5);
          pwVar4 = pwVar6 + 0xc;
          uVar8 = alStack_80[3] &
                  (((((ulonglong)pbVar14[-2] ^ 0xcbf29ce484222325) * 0x100000001b3 ^
                    (ulonglong)pbVar14[-1]) * 0x100000001b3 ^ (ulonglong)*pbVar14) * 0x100000001b3 ^
                  (ulonglong)pbVar14[1]) * 0x100000001b3;
          lVar7 = *(longlong *)(alStack_80[0] + 8 + uVar8 * 0x10);
          if (lVar7 == lStack_90) {
LAB_1400b3050:
            lVar7 = 0;
          }
          else {
            iVar2 = *(int *)(lVar7 + 0x10);
            while (*(int *)(pbVar14 + -2) != iVar2) {
              if (lVar7 == *(longlong *)(alStack_80[0] + uVar8 * 0x10)) goto LAB_1400b3050;
              lVar7 = *(longlong *)(lVar7 + 8);
              iVar2 = *(int *)(lVar7 + 0x10);
            }
          }
          local_b8 = pwVar4;
          if (lVar7 == 0) {
            uVar11 = 0xd;
            pwVar9 = L"(Unregisterd)";
LAB_1400b30cc:
            FUN_140005a10(&local_b8,pwVar9,uVar11);
            pwVar4 = local_b8;
          }
          else {
            plVar5 = (longlong *)FUN_1400b34c0(&local_98,local_128,pbVar14 + -2);
            pwVar9 = *(wchar_t **)(*plVar5 + 0x18);
            if (pwVar9 + -0xc != pwVar6) {
              if ((*(int *)(pwVar6 + 8) < 0) ||
                 (*(longlong *)(pwVar9 + -0xc) != *(longlong *)pwVar6)) {
                uVar11 = *(undefined4 *)(pwVar9 + -8);
                goto LAB_1400b30cc;
              }
              lVar7 = FUN_140008cf0();
              LOCK();
              pwVar4 = pwVar6 + 8;
              iVar2 = *(int *)pwVar4;
              *(int *)pwVar4 = *(int *)pwVar4 + -1;
              UNLOCK();
              if (iVar2 < 2) {
                (**(code **)(**(longlong **)pwVar6 + 8))(*(longlong **)pwVar6,pwVar6);
              }
              pwVar4 = (wchar_t *)(lVar7 + 0x18);
            }
          }
          uStack_100._0_4_ = SUB84(pwVar4,0);
          uStack_100._4_4_ = (undefined4)((ulonglong)pwVar4 >> 0x20);
          SendMessageW(*(HWND *)(param_1 + 0x528),0x104c,0,(LPARAM)&local_118);
          local_358 = local_358 + 1;
          LOCK();
          pwVar6 = pwVar4 + -4;
          iVar2 = *(int *)pwVar6;
          *(int *)pwVar6 = *(int *)pwVar6 + -1;
          UNLOCK();
          if (iVar2 < 2) {
            (**(code **)(**(longlong **)(pwVar4 + -0xc) + 8))();
          }
          uVar13 = local_358;
        }
        if (plVar3 != (longlong *)0x0) {
          LOCK();
          plVar5 = plVar3 + 1;
          lVar7 = *plVar5;
          *(int *)plVar5 = (int)*plVar5 + -1;
          UNLOCK();
          if ((int)lVar7 == 1) {
            (**(code **)*plVar3)(plVar3);
            LOCK();
            piVar1 = (int *)((longlong)plVar3 + 0xc);
            iVar2 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar2 == 1) {
              (**(code **)(*plVar3 + 8))(plVar3);
            }
          }
        }
        puVar12 = puVar12 + 3;
        pbVar14 = pbVar14 + 0x18;
      } while (puVar12 != local_298);
    }
    lVar7 = *(longlong *)(*(longlong *)(param_1 + 0x4e0) + 0x1f0) -
            *(longlong *)(*(longlong *)(param_1 + 0x4e0) + 0x1e8);
    if (lVar7 / 0x18 + (lVar7 >> 0x3f) == lVar7 >> 0x3f) {
      local_b8 = (wchar_t *)0x0;
      FUN_1400c0ae0(lVar7,&local_b8,0x189);
      local_114 = local_114 & 0xffffffff00000000;
      uStack_100._0_4_ = 0;
      uStack_100._4_4_ = 0;
      SendMessageW(*(HWND *)(param_1 + 0x528),0x104d,0,(LPARAM)&local_118);
      local_114 = CONCAT44(4,(undefined4)local_114);
      uStack_100._0_4_ = SUB84(local_b8,0);
      uStack_100._4_4_ = (undefined4)((ulonglong)local_b8 >> 0x20);
      SendMessageW(*(HWND *)(param_1 + 0x528),0x104c,0,(LPARAM)&local_118);
      LOCK();
      pwVar4 = local_b8 + -4;
      iVar2 = *(int *)pwVar4;
      *(int *)pwVar4 = *(int *)pwVar4 + -1;
      UNLOCK();
      if (iVar2 < 2) {
        (**(code **)(**(longlong **)(local_b8 + -0xc) + 8))();
      }
    }
    SendMessageW(*(HWND *)(param_1 + 0x528),0x101e,4,0xfffe);
    FUN_1400b32d0(&local_98);
  }
  return;
}


=== FUN_1400b32d0 1400b32d0

void FUN_1400b32d0(longlong param_1)

{
  longlong lVar1;
  longlong lVar2;
  ulonglong uVar3;
  
  lVar1 = *(longlong *)(param_1 + 0x18);
  if (lVar1 != 0) {
    uVar3 = *(longlong *)(param_1 + 0x28) - lVar1 & 0xfffffffffffffff8;
    lVar2 = lVar1;
    if (0xfff < uVar3) {
      lVar2 = *(longlong *)(lVar1 + -8);
      if (0x1f < (lVar1 - lVar2) - 8U) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(lVar1 - lVar2,uVar3 + 0x27);
      }
    }
    FUN_140004c40(lVar2);
    *(undefined8 *)(param_1 + 0x18) = 0;
    *(undefined8 *)(param_1 + 0x20) = 0;
    *(undefined8 *)(param_1 + 0x28) = 0;
  }
  FUN_1400b37a0();
  FUN_140004c40(*(undefined8 *)(param_1 + 8),0x20);
  return;
}


=== FUN_1400b3350 1400b3350

void FUN_1400b3350(undefined8 *param_1)

{
  FUN_1400b37a0(param_1,*param_1);
  FUN_140004c40(*param_1,0x20);
  return;
}


=== FUN_1400b3380 1400b3380

void FUN_1400b3380(ulonglong *param_1,ulonglong param_2,undefined8 param_3)

{
  undefined8 *puVar1;
  longlong lVar2;
  ulonglong uVar3;
  ulonglong uVar4;
  ulonglong uVar5;
  undefined8 *puVar6;
  
  puVar6 = (undefined8 *)*param_1;
  lVar2 = (longlong)param_1[1] - (longlong)puVar6;
  if ((ulonglong)(lVar2 >> 3) < param_2) {
    if (0x1fffffffffffffff < param_2) {
LAB_1400b34b2:
                    /* WARNING: Subroutine does not return */
      FUN_140002740();
    }
    uVar4 = param_2 * 8;
    if (uVar4 == 0) {
      puVar6 = (undefined8 *)0x0;
    }
    else if (uVar4 < 0x1000) {
      puVar6 = (undefined8 *)FUN_1400f3188(uVar4);
    }
    else {
      if (uVar4 + 0x27 <= uVar4) goto LAB_1400b34b2;
      lVar2 = FUN_1400f3188();
      if (lVar2 == 0) goto LAB_1400b34b8;
      puVar6 = (undefined8 *)(lVar2 + 0x27U & 0xffffffffffffffe0);
      puVar6[-1] = lVar2;
    }
    uVar4 = *param_1;
    lVar2 = (longlong)(param_1[2] - uVar4) >> 3;
    if (lVar2 != 0) {
      uVar5 = lVar2 * 8;
      uVar3 = uVar4;
      if (0xfff < uVar5) {
        uVar3 = *(ulonglong *)(uVar4 - 8);
        uVar5 = uVar5 + 0x27;
        if (0x1f < (uVar4 - uVar3) - 8) {
LAB_1400b34b8:
                    /* WARNING: Subroutine does not return */
          FUN_1402a2d34();
        }
      }
      FUN_140004c40(uVar3,uVar5);
    }
    puVar1 = puVar6 + param_2;
    *param_1 = (ulonglong)puVar6;
    param_1[1] = (ulonglong)puVar1;
    param_1[2] = (ulonglong)puVar1;
    for (; puVar6 != puVar1; puVar6 = puVar6 + 1) {
      *puVar6 = param_3;
    }
  }
  else {
    uVar4 = lVar2 + 7U >> 3;
    if ((undefined8 *)param_1[1] < puVar6) {
      uVar4 = 0;
    }
    if (uVar4 != 0) {
      for (; uVar4 != 0; uVar4 = uVar4 - 1) {
        *puVar6 = param_3;
        puVar6 = puVar6 + 1;
      }
      return;
    }
  }
  return;
}


=== FUN_1400b34c0 1400b34c0

undefined8 * FUN_1400b34c0(float *param_1,undefined8 *param_2,byte *param_3,undefined4 param_4)

{
  float *pfVar1;
  int iVar2;
  ulonglong uVar3;
  undefined8 *puVar4;
  undefined8 *puVar5;
  longlong *plVar6;
  longlong lVar7;
  ulonglong uVar8;
  ulonglong uVar9;
  ulonglong uVar10;
  longlong *plVar11;
  float fVar12;
  
  uVar10 = (((((ulonglong)*param_3 ^ 0xcbf29ce484222325) * 0x100000001b3 ^ (ulonglong)param_3[1]) *
             0x100000001b3 ^ (ulonglong)param_3[2]) * 0x100000001b3 ^ (ulonglong)param_3[3]) *
           0x100000001b3;
  plVar6 = *(longlong **)
            (*(longlong *)(param_1 + 6) + 8 + (uVar10 & *(ulonglong *)(param_1 + 0xc)) * 0x10);
  pfVar1 = param_1 + 2;
  plVar11 = *(longlong **)pfVar1;
  if (plVar6 != plVar11) {
    iVar2 = (int)plVar6[2];
    plVar11 = plVar6;
    while( true ) {
      if (*(int *)param_3 == iVar2) {
        *param_2 = plVar11;
        *(undefined1 *)(param_2 + 1) = 0;
        return param_2;
      }
      if (plVar11 ==
          *(longlong **)
           (*(longlong *)(param_1 + 6) + (uVar10 & *(ulonglong *)(param_1 + 0xc)) * 0x10)) break;
      plVar11 = (longlong *)plVar11[1];
      iVar2 = (int)plVar11[2];
    }
  }
  if (*(longlong *)(param_1 + 4) == 0x7ffffffffffffff) {
                    /* WARNING: Subroutine does not return */
    FUN_1400f0d38("unordered_map/set too long");
  }
  puVar5 = (undefined8 *)FUN_1400f3188(0x20,pfVar1,param_3,param_4,pfVar1,0);
  *(undefined4 *)(puVar5 + 2) = *(undefined4 *)param_3;
  plVar6 = (longlong *)FUN_140101490();
  if (plVar6 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  lVar7 = (**(code **)(*plVar6 + 0x18))(plVar6);
  puVar5[3] = lVar7 + 0x18;
  uVar3 = *(ulonglong *)(param_1 + 0xe);
  if (*param_1 < (float)(*(longlong *)(param_1 + 4) + 1) / (float)uVar3) {
    fVar12 = ceilf((float)(*(longlong *)(param_1 + 4) + 1) / *param_1);
    lVar7 = 0;
    if ((DAT_140398800 <= fVar12) && (fVar12 = fVar12 - DAT_140398800, fVar12 < DAT_140398800)) {
      lVar7 = -0x8000000000000000;
    }
    uVar8 = 8;
    if (8 < (ulonglong)((longlong)fVar12 + lVar7)) {
      uVar8 = (longlong)fVar12 + lVar7;
    }
    uVar9 = uVar3;
    if ((uVar3 < uVar8) && ((0x1ff < uVar3 || (uVar9 = uVar3 * 8, uVar3 * 8 < uVar8)))) {
      uVar9 = uVar8;
    }
    FUN_1400b3880(param_1,uVar9);
    plVar6 = *(longlong **)
              (*(longlong *)(param_1 + 6) + 8 + (*(ulonglong *)(param_1 + 0xc) & uVar10) * 0x10);
    plVar11 = *(longlong **)(param_1 + 2);
    if (plVar6 != plVar11) {
      iVar2 = (int)plVar6[2];
      plVar11 = plVar6;
      while (*(int *)(puVar5 + 2) != iVar2) {
        if (plVar11 ==
            *(longlong **)
             (*(longlong *)(param_1 + 6) + (*(ulonglong *)(param_1 + 0xc) & uVar10) * 0x10))
        goto LAB_1400b3711;
        plVar11 = (longlong *)plVar11[1];
        iVar2 = (int)plVar11[2];
      }
      plVar11 = (longlong *)*plVar11;
    }
  }
LAB_1400b3711:
  puVar4 = (undefined8 *)plVar11[1];
  *(longlong *)(param_1 + 4) = *(longlong *)(param_1 + 4) + 1;
  *puVar5 = plVar11;
  puVar5[1] = puVar4;
  *puVar4 = puVar5;
  plVar11[1] = (longlong)puVar5;
  lVar7 = *(longlong *)(param_1 + 6);
  uVar10 = *(ulonglong *)(param_1 + 0xc) & uVar10;
  plVar6 = *(longlong **)(lVar7 + uVar10 * 0x10);
  if (plVar6 == *(longlong **)(param_1 + 2)) {
    *(undefined8 **)(lVar7 + uVar10 * 0x10) = puVar5;
  }
  else {
    if (plVar6 == plVar11) {
      *(undefined8 **)(lVar7 + uVar10 * 0x10) = puVar5;
      goto LAB_1400b376c;
    }
    if (*(undefined8 **)(lVar7 + 8 + uVar10 * 0x10) != puVar4) goto LAB_1400b376c;
  }
  *(undefined8 **)(lVar7 + 8 + uVar10 * 0x10) = puVar5;
LAB_1400b376c:
  *param_2 = puVar5;
  *(undefined1 *)(param_2 + 1) = 1;
  return param_2;
}


=== FUN_1400b37a0 1400b37a0

void FUN_1400b37a0(undefined8 param_1,undefined8 *param_2)

{
  int *piVar1;
  int iVar2;
  longlong lVar3;
  undefined8 *puVar4;
  undefined8 *puVar5;
  
  *(undefined8 *)param_2[1] = 0;
  puVar5 = (undefined8 *)*param_2;
  while (puVar5 != (undefined8 *)0x0) {
    lVar3 = puVar5[3];
    puVar4 = (undefined8 *)*puVar5;
    LOCK();
    piVar1 = (int *)(lVar3 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(lVar3 + -0x18) + 8))();
    }
    FUN_140004c40(puVar5,0x20);
    puVar5 = puVar4;
  }
  return;
}


=== FUN_1400b3810 1400b3810

void FUN_1400b3810(longlong param_1)

{
  int *piVar1;
  int iVar2;
  longlong lVar3;
  
  if (*(longlong *)(param_1 + 8) != 0) {
    lVar3 = *(longlong *)(*(longlong *)(param_1 + 8) + 0x18);
    LOCK();
    piVar1 = (int *)(lVar3 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(lVar3 + -0x18) + 8))();
    }
  }
  if (*(longlong *)(param_1 + 8) == 0) {
    return;
  }
  FUN_140004c40(*(longlong *)(param_1 + 8),0x20);
  return;
}


=== FUN_1400b3880 1400b3880

void FUN_1400b3880(longlong param_1,ulonglong param_2)

{
  longlong *plVar1;
  longlong *plVar2;
  longlong *plVar3;
  longlong *plVar4;
  undefined8 *puVar5;
  undefined8 *puVar6;
  longlong *plVar7;
  ulonglong uVar8;
  longlong lVar9;
  undefined8 *puVar10;
  
  for (lVar9 = 0x3f; 0xfffffffffffffffU >> lVar9 == 0; lVar9 = lVar9 + -1) {
  }
  if ((ulonglong)(1L << ((byte)lVar9 & 0x3f)) < param_2) {
                    /* WARNING: Subroutine does not return */
    FUN_1400f0d38("invalid hash bucket count");
  }
  plVar1 = *(longlong **)(param_1 + 8);
  uVar8 = param_2 - 1 | 1;
  lVar9 = 0x3f;
  if (uVar8 != 0) {
    for (; uVar8 >> lVar9 == 0; lVar9 = lVar9 + -1) {
    }
  }
  lVar9 = 1L << ((char)lVar9 + 1U & 0x3f);
  FUN_1400b3380(param_1 + 0x18,lVar9 * 2,plVar1);
  *(longlong *)(param_1 + 0x38) = lVar9;
  *(longlong *)(param_1 + 0x30) = lVar9 + -1;
  plVar7 = (longlong *)**(undefined8 **)(param_1 + 8);
joined_r0x0001400b38f2:
  do {
    while( true ) {
      while( true ) {
        if (plVar7 == plVar1) {
          return;
        }
        plVar2 = (longlong *)*plVar7;
        puVar10 = (undefined8 *)
                  ((*(ulonglong *)(param_1 + 0x30) &
                   (((((ulonglong)*(byte *)(plVar7 + 2) ^ 0xcbf29ce484222325) * 0x100000001b3 ^
                     (ulonglong)*(byte *)((longlong)plVar7 + 0x11)) * 0x100000001b3 ^
                    (ulonglong)*(byte *)((longlong)plVar7 + 0x12)) * 0x100000001b3 ^
                   (ulonglong)*(byte *)((longlong)plVar7 + 0x13)) * 0x100000001b3) * 0x10 +
                  *(longlong *)(param_1 + 0x18));
        if ((longlong *)*puVar10 != plVar1) break;
        *puVar10 = plVar7;
        puVar10[1] = plVar7;
        plVar7 = plVar2;
      }
      plVar3 = (longlong *)puVar10[1];
      if ((int)plVar7[2] != (int)plVar3[2]) break;
      plVar3 = (longlong *)*plVar3;
      if (plVar3 != plVar7) {
        plVar4 = (longlong *)plVar7[1];
        *plVar4 = (longlong)plVar2;
        puVar5 = (undefined8 *)plVar2[1];
        *puVar5 = plVar3;
        puVar6 = (undefined8 *)plVar3[1];
        *puVar6 = plVar7;
        plVar3[1] = (longlong)puVar5;
        plVar2[1] = (longlong)plVar4;
        plVar7[1] = (longlong)puVar6;
      }
      puVar10[1] = plVar7;
      plVar7 = plVar2;
    }
    do {
      if ((longlong *)*puVar10 == plVar3) {
        plVar4 = (longlong *)plVar7[1];
        *plVar4 = (longlong)plVar2;
        puVar5 = (undefined8 *)plVar2[1];
        *puVar5 = plVar3;
        puVar6 = (undefined8 *)plVar3[1];
        *puVar6 = plVar7;
        plVar3[1] = (longlong)puVar5;
        plVar2[1] = (longlong)plVar4;
        plVar7[1] = (longlong)puVar6;
        *puVar10 = plVar7;
        plVar7 = plVar2;
        goto joined_r0x0001400b38f2;
      }
      plVar3 = (longlong *)plVar3[1];
    } while ((int)plVar7[2] != (int)plVar3[2]);
    lVar9 = *plVar3;
    plVar3 = (longlong *)plVar7[1];
    *plVar3 = (longlong)plVar2;
    plVar4 = (longlong *)plVar2[1];
    *plVar4 = lVar9;
    puVar10 = *(undefined8 **)(lVar9 + 8);
    *puVar10 = plVar7;
    *(longlong **)(lVar9 + 8) = plVar4;
    plVar2[1] = (longlong)plVar3;
    plVar7[1] = (longlong)puVar10;
    plVar7 = plVar2;
  } while( true );
}


=== FUN_1400b3a40 1400b3a40

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400b3a40(longlong *param_1,longlong param_2,longlong param_3,undefined8 param_4)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  longlong lVar6;
  longlong lVar7;
  undefined8 *puVar8;
  undefined4 *puVar9;
  undefined1 auStack_88 [32];
  undefined8 local_68;
  longlong local_58;
  longlong *local_50;
  undefined4 local_48;
  ulonglong local_40;
  
  local_40 = DAT_1403f19c0 ^ (ulonglong)auStack_88;
  lVar6 = param_2 - (longlong)param_1;
  while( true ) {
    if (lVar6 < 0x318) {
      FUN_1400b3fa0(param_1,param_2,param_4);
      return;
    }
    if (param_3 < 1) break;
    FUN_1400b41b0(&local_58,param_1,param_2,param_4);
    plVar5 = local_50;
    lVar7 = local_58;
    param_3 = (param_3 >> 1) + (param_3 >> 2);
    lVar6 = (param_2 - (longlong)local_50) / 6 + (param_2 - (longlong)local_50 >> 0x3f);
    if ((local_58 - (longlong)param_1) / 0x18 < (lVar6 >> 2) - (lVar6 >> 0x3f)) {
      FUN_1400b3a40(param_1,local_58,param_3,param_4);
      lVar7 = param_2;
      param_1 = plVar5;
    }
    else {
      FUN_1400b3a40(local_50,param_2,param_3,param_4);
    }
    lVar6 = lVar7 - (longlong)param_1;
    param_2 = lVar7;
  }
  lVar6 = (param_2 - (longlong)param_1) / 6 + (param_2 - (longlong)param_1 >> 0x3f);
  lVar7 = (lVar6 >> 2) - (lVar6 >> 0x3f);
  lVar6 = lVar7 >> 1;
  if (0 < lVar6) {
    puVar8 = (undefined8 *)((longlong)param_1 + lVar6 * 0x18 + -0x10);
    do {
      local_58 = puVar8[-1];
      lVar6 = lVar6 + -1;
      local_50 = (longlong *)*puVar8;
      puVar8[-1] = 0;
      *puVar8 = 0;
      local_48 = *(undefined4 *)(puVar8 + 1);
      local_68 = param_4;
      FUN_1400b4560(param_1,lVar6,lVar7,&local_58);
      plVar5 = local_50;
      if (local_50 != (longlong *)0x0) {
        LOCK();
        plVar1 = local_50 + 1;
        lVar4 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*local_50)(local_50);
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
      puVar8 = puVar8 + -3;
    } while (0 < lVar6);
  }
  if (lVar7 < 2) {
    return;
  }
  puVar9 = (undefined4 *)(param_2 + -8);
  do {
    if (1 < ((8 - (longlong)param_1) + (longlong)puVar9) / 0x18) {
      local_58 = *(longlong *)(puVar9 + -4);
      local_50 = *(longlong **)(puVar9 + -2);
      *(undefined8 *)(puVar9 + -4) = 0;
      *(undefined8 *)(puVar9 + -2) = 0;
      local_48 = *puVar9;
      FUN_140004910(puVar9 + -4,param_1);
      *puVar9 = *(undefined4 *)((longlong)param_1 + 0x10);
      local_68 = param_4;
      FUN_1400b4560(param_1,0,((-0x10 - (longlong)param_1) + (longlong)puVar9) / 0x18,&local_58);
      plVar5 = local_50;
      if (local_50 != (longlong *)0x0) {
        LOCK();
        plVar1 = local_50 + 1;
        lVar6 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar6 == 1) {
          (**(code **)*local_50)(local_50);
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
    }
    puVar9 = puVar9 + -6;
  } while (0x2f < (8 - (longlong)param_1) + (longlong)puVar9);
  return;
}


=== FUN_1400b3d20 1400b3d20

undefined8 * FUN_1400b3d20(float *param_1,undefined8 *param_2,byte *param_3,undefined4 param_4)

{
  float *pfVar1;
  int iVar2;
  undefined8 *puVar3;
  undefined8 *puVar4;
  longlong lVar5;
  ulonglong uVar6;
  ulonglong uVar7;
  undefined8 *puVar8;
  ulonglong uVar9;
  undefined8 *puVar10;
  ulonglong uVar11;
  float fVar12;
  
  uVar11 = (((((ulonglong)*param_3 ^ 0xcbf29ce484222325) * 0x100000001b3 ^ (ulonglong)param_3[1]) *
             0x100000001b3 ^ (ulonglong)param_3[2]) * 0x100000001b3 ^ (ulonglong)param_3[3]) *
           0x100000001b3;
  uVar7 = uVar11 & *(ulonglong *)(param_1 + 0xc);
  puVar8 = (undefined8 *)(uVar7 * 2);
  puVar4 = *(undefined8 **)(*(longlong *)(param_1 + 6) + 8 + uVar7 * 0x10);
  pfVar1 = param_1 + 2;
  puVar10 = *(undefined8 **)pfVar1;
  if (puVar4 != puVar10) {
    puVar8 = *(undefined8 **)(*(longlong *)(param_1 + 6) + uVar7 * 0x10);
    iVar2 = *(int *)(puVar4 + 2);
    puVar10 = puVar4;
    while( true ) {
      if (*(int *)param_3 == iVar2) {
        *param_2 = puVar10;
        *(undefined1 *)(param_2 + 1) = 0;
        return param_2;
      }
      if (puVar10 == puVar8) break;
      puVar10 = (undefined8 *)puVar10[1];
      iVar2 = *(int *)(puVar10 + 2);
    }
  }
  if (*(longlong *)(param_1 + 4) == 0x7ffffffffffffff) {
                    /* WARNING: Subroutine does not return */
    FUN_1400f0d38("unordered_map/set too long");
  }
  puVar4 = (undefined8 *)FUN_1400f3188(0x20,puVar8,param_3,param_4,pfVar1,0);
  *(undefined4 *)(puVar4 + 2) = *(undefined4 *)param_3;
  lVar5 = FUN_140008cf0(*(longlong *)(param_3 + 8) + -0x18);
  puVar4[3] = lVar5 + 0x18;
  uVar7 = *(ulonglong *)(param_1 + 0xe);
  if (*param_1 < (float)(*(longlong *)(param_1 + 4) + 1) / (float)uVar7) {
    fVar12 = ceilf((float)(*(longlong *)(param_1 + 4) + 1) / *param_1);
    lVar5 = 0;
    if ((DAT_140398800 <= fVar12) && (fVar12 = fVar12 - DAT_140398800, fVar12 < DAT_140398800)) {
      lVar5 = -0x8000000000000000;
    }
    uVar6 = 8;
    if (8 < (ulonglong)((longlong)fVar12 + lVar5)) {
      uVar6 = (longlong)fVar12 + lVar5;
    }
    uVar9 = uVar7;
    if ((uVar7 < uVar6) && ((0x1ff < uVar7 || (uVar9 = uVar7 * 8, uVar7 * 8 < uVar6)))) {
      uVar9 = uVar6;
    }
    FUN_1400b3880(param_1,uVar9);
    puVar8 = *(undefined8 **)
              (*(longlong *)(param_1 + 6) + 8 + (uVar11 & *(ulonglong *)(param_1 + 0xc)) * 0x10);
    puVar10 = *(undefined8 **)pfVar1;
    if (puVar8 != puVar10) {
      iVar2 = *(int *)(puVar8 + 2);
      puVar10 = puVar8;
      while (*(int *)(puVar4 + 2) != iVar2) {
        if (puVar10 ==
            *(undefined8 **)
             (*(longlong *)(param_1 + 6) + (uVar11 & *(ulonglong *)(param_1 + 0xc)) * 0x10))
        goto LAB_1400b3f31;
        puVar10 = (undefined8 *)puVar10[1];
        iVar2 = *(int *)(puVar10 + 2);
      }
      puVar10 = (undefined8 *)*puVar10;
    }
  }
LAB_1400b3f31:
  puVar8 = (undefined8 *)puVar10[1];
  *(longlong *)(param_1 + 4) = *(longlong *)(param_1 + 4) + 1;
  *puVar4 = puVar10;
  puVar4[1] = puVar8;
  *puVar8 = puVar4;
  puVar10[1] = puVar4;
  lVar5 = *(longlong *)(param_1 + 6);
  uVar11 = uVar11 & *(ulonglong *)(param_1 + 0xc);
  puVar3 = *(undefined8 **)(lVar5 + uVar11 * 0x10);
  if (puVar3 == *(undefined8 **)pfVar1) {
    *(undefined8 **)(lVar5 + uVar11 * 0x10) = puVar4;
  }
  else {
    if (puVar3 == puVar10) {
      *(undefined8 **)(lVar5 + uVar11 * 0x10) = puVar4;
      goto LAB_1400b3f7e;
    }
    if (*(undefined8 **)(lVar5 + 8 + uVar11 * 0x10) != puVar8) goto LAB_1400b3f7e;
  }
  *(undefined8 **)(lVar5 + 8 + uVar11 * 0x10) = puVar4;
LAB_1400b3f7e:
  *param_2 = puVar4;
  *(undefined1 *)(param_2 + 1) = 1;
  return param_2;
}


=== FUN_1400b3fa0 1400b3fa0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 * FUN_1400b3fa0(undefined8 *param_1,undefined8 *param_2,longlong param_3)

{
  longlong *plVar1;
  int *piVar2;
  undefined8 uVar3;
  undefined8 *puVar4;
  longlong lVar5;
  longlong *plVar6;
  undefined8 *puVar7;
  int iVar8;
  int iVar9;
  undefined8 *puVar10;
  undefined8 *puVar11;
  undefined1 auStack_68 [32];
  undefined8 local_48;
  longlong *local_40;
  undefined4 local_38;
  ulonglong local_30;
  
  local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  puVar4 = param_1;
  if (param_1 != param_2) {
    while (puVar4 = puVar4 + 3, puVar4 != param_2) {
      local_48 = *puVar4;
      puVar10 = puVar4 + 2;
      *puVar4 = 0;
      local_40 = (longlong *)puVar4[1];
      puVar4[1] = 0;
      local_38 = *(undefined4 *)puVar10;
      uVar3 = *(undefined8 *)(*(longlong *)(param_3 + 0x4e0) + 0x180);
      iVar8 = FUN_14004ab60(uVar3,&local_48);
      iVar9 = FUN_14004ab60(uVar3,param_1);
      puVar7 = puVar4;
      if (iVar8 < iVar9) {
        while (puVar7 != param_1) {
          puVar7 = puVar10 + -5;
          FUN_140004910(puVar10 + -2,puVar7);
          *(undefined4 *)puVar10 = *(undefined4 *)(puVar10 + -3);
          puVar10 = puVar10 + -3;
        }
        FUN_140004910(param_1,&local_48);
        *(undefined4 *)(param_1 + 2) = local_38;
      }
      else {
        uVar3 = *(undefined8 *)(*(longlong *)(param_3 + 0x4e0) + 0x180);
        iVar8 = FUN_14004ab60(uVar3,&local_48);
        iVar9 = FUN_14004ab60(uVar3,puVar4 + -3);
        puVar7 = puVar4 + -3;
        puVar10 = puVar4;
        puVar11 = puVar4;
        if (iVar8 < iVar9) {
          do {
            puVar11 = puVar7;
            FUN_140004910(puVar10,puVar11);
            *(undefined4 *)(puVar10 + 2) = *(undefined4 *)(puVar11 + 2);
            uVar3 = *(undefined8 *)(*(longlong *)(param_3 + 0x4e0) + 0x180);
            iVar8 = FUN_14004ab60(uVar3,&local_48);
            iVar9 = FUN_14004ab60(uVar3,puVar11 + -3);
            puVar7 = puVar11 + -3;
            puVar10 = puVar11;
          } while (iVar8 < iVar9);
        }
        FUN_140004910(puVar11,&local_48);
        *(undefined4 *)(puVar11 + 2) = local_38;
      }
      plVar6 = local_40;
      if (local_40 != (longlong *)0x0) {
        LOCK();
        plVar1 = local_40 + 1;
        lVar5 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*local_40)(local_40);
          LOCK();
          piVar2 = (int *)((longlong)plVar6 + 0xc);
          iVar8 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar8 == 1) {
            (**(code **)(*plVar6 + 8))(plVar6);
          }
        }
      }
    }
  }
  return param_2;
}


=== FUN_1400b41b0 1400b41b0

void FUN_1400b41b0(ulonglong *param_1,ulonglong param_2,ulonglong param_3,longlong param_4)

{
  undefined8 uVar1;
  int iVar2;
  int iVar3;
  longlong lVar4;
  longlong lVar5;
  ulonglong uVar6;
  ulonglong uVar7;
  ulonglong uVar8;
  ulonglong uVar9;
  ulonglong uVar10;
  ulonglong uVar11;
  ulonglong local_res20;
  
  lVar5 = param_3 - 0x18;
  uVar7 = ((longlong)(param_3 - param_2) / 0x18 >> 1) * 0x18 + param_2;
  lVar4 = (longlong)(lVar5 - param_2) / 0x18;
  uVar10 = param_2;
  if (0x28 < lVar4) {
    lVar4 = lVar4 + 1 >> 3;
    uVar10 = lVar4 * 0x18 + param_2;
    FUN_1400b47c0(param_2,uVar10,lVar4 * 0x30 + param_2,param_4);
    FUN_1400b47c0(uVar7 + lVar4 * -0x18,uVar7,lVar4 * 0x18 + uVar7,param_4);
    lVar5 = lVar5 + lVar4 * -0x18;
    FUN_1400b47c0((param_3 - 0x18) + lVar4 * -0x30,lVar5,param_3 - 0x18,param_4);
  }
  FUN_1400b47c0(uVar10,uVar7,lVar5,param_4);
  uVar10 = uVar7 + 0x18;
  if (param_2 < uVar7) {
    while( true ) {
      uVar9 = uVar7 - 0x18;
      uVar1 = *(undefined8 *)(*(longlong *)(param_4 + 0x4e0) + 0x180);
      iVar2 = FUN_14004ab60(uVar1,uVar9);
      iVar3 = FUN_14004ab60(uVar1,uVar7);
      if (iVar2 < iVar3) break;
      uVar1 = *(undefined8 *)(*(longlong *)(param_4 + 0x4e0) + 0x180);
      iVar2 = FUN_14004ab60(uVar1,uVar7);
      iVar3 = FUN_14004ab60(uVar1,uVar9);
      if ((iVar2 < iVar3) || (uVar7 = uVar9, uVar9 <= param_2)) break;
    }
  }
  if (uVar10 < param_3) {
    while( true ) {
      uVar1 = *(undefined8 *)(*(longlong *)(param_4 + 0x4e0) + 0x180);
      iVar2 = FUN_14004ab60(uVar1,uVar10);
      iVar3 = FUN_14004ab60(uVar1,uVar7);
      if (iVar2 < iVar3) break;
      uVar1 = *(undefined8 *)(*(longlong *)(param_4 + 0x4e0) + 0x180);
      iVar2 = FUN_14004ab60(uVar1,uVar7);
      iVar3 = FUN_14004ab60(uVar1,uVar10);
      if ((iVar2 < iVar3) || (uVar10 = uVar10 + 0x18, param_3 <= uVar10)) break;
    }
  }
  uVar9 = uVar7;
  uVar11 = uVar10;
  local_res20 = uVar10;
LAB_1400b4380:
  do {
    uVar6 = uVar10;
    if (uVar10 < param_3) {
      do {
        uVar1 = *(undefined8 *)(*(longlong *)(param_4 + 0x4e0) + 0x180);
        iVar2 = FUN_14004ab60(uVar1,uVar7);
        iVar3 = FUN_14004ab60(uVar1,uVar10);
        if (iVar3 <= iVar2) {
          uVar1 = *(undefined8 *)(*(longlong *)(param_4 + 0x4e0) + 0x180);
          iVar2 = FUN_14004ab60(uVar1,uVar10);
          iVar3 = FUN_14004ab60(uVar1,uVar7);
          if (iVar2 < iVar3) break;
          if (uVar11 != uVar10) {
            FUN_1400b4710(uVar11,uVar10);
          }
          uVar11 = uVar11 + 0x18;
        }
        uVar10 = uVar10 + 0x18;
      } while (uVar10 < param_3);
      uVar6 = uVar10;
      local_res20 = uVar10;
    }
    uVar10 = uVar6;
    uVar8 = uVar9;
    if (param_2 < uVar9) {
      do {
        uVar8 = uVar8 - 0x18;
        uVar1 = *(undefined8 *)(*(longlong *)(param_4 + 0x4e0) + 0x180);
        iVar2 = FUN_14004ab60(uVar1,uVar8);
        iVar3 = FUN_14004ab60(uVar1,uVar7);
        if (iVar3 <= iVar2) {
          uVar1 = *(undefined8 *)(*(longlong *)(param_4 + 0x4e0) + 0x180);
          iVar2 = FUN_14004ab60(uVar1,uVar7);
          iVar3 = FUN_14004ab60(uVar1,uVar8);
          if (iVar2 < iVar3) break;
          uVar7 = uVar7 - 0x18;
          if (uVar7 != uVar8) {
            FUN_1400b4710(uVar7,uVar8);
          }
        }
        uVar9 = uVar9 - 0x18;
      } while (param_2 < uVar9);
      uVar10 = local_res20;
    }
    if (uVar9 == param_2) {
      if (uVar10 == param_3) {
        *param_1 = uVar7;
        param_1[1] = uVar11;
        return;
      }
      if (uVar11 != uVar10) {
        FUN_1400b4710(uVar7,uVar11);
      }
      uVar11 = uVar11 + 0x18;
      uVar8 = uVar6;
      uVar6 = uVar7;
      uVar7 = uVar7 + 0x18;
LAB_1400b4516:
      uVar10 = uVar10 + 0x18;
      FUN_1400b4710(uVar6,uVar8);
      local_res20 = uVar10;
      goto LAB_1400b4380;
    }
    uVar8 = uVar9 - 0x18;
    uVar9 = uVar8;
    if (uVar10 != param_3) goto LAB_1400b4516;
    uVar7 = uVar7 - 0x18;
    if (uVar8 != uVar7) {
      FUN_1400b4710(uVar8,uVar7);
    }
    uVar11 = uVar11 - 0x18;
    FUN_1400b4710(uVar7,uVar11);
  } while( true );
}


=== FUN_1400b4560 1400b4560

void FUN_1400b4560(longlong param_1,longlong param_2,ulonglong param_3,longlong param_4,
                  longlong param_5)

{
  longlong lVar1;
  undefined8 uVar2;
  int iVar3;
  int iVar4;
  longlong lVar5;
  longlong lVar6;
  longlong lVar7;
  
  lVar7 = (longlong)(param_3 - 1) >> 1;
  lVar6 = param_2;
  if (param_2 < lVar7) {
    lVar5 = param_2;
    do {
      uVar2 = *(undefined8 *)(*(longlong *)(param_5 + 0x4e0) + 0x180);
      lVar6 = param_1 + (lVar5 * 2 + 2) * 0x18;
      iVar3 = FUN_14004ab60(uVar2,lVar6);
      iVar4 = FUN_14004ab60(uVar2,lVar6 + -0x18);
      lVar6 = (ulonglong)(iVar4 <= iVar3) + 1 + lVar5 * 2;
      lVar1 = param_1 + lVar6 * 0x18;
      lVar5 = param_1 + lVar5 * 0x18;
      FUN_140004910(lVar5,lVar1);
      *(undefined4 *)(lVar5 + 0x10) = *(undefined4 *)(lVar1 + 0x10);
      lVar5 = lVar6;
    } while (lVar6 < lVar7);
  }
  if ((lVar6 == lVar7) && ((param_3 & 1) == 0)) {
    lVar7 = param_1 + param_3 * 0x18;
    lVar6 = param_1 + lVar6 * 0x18;
    FUN_140004910(lVar6,lVar7 + -0x18);
    *(undefined4 *)(lVar6 + 0x10) = *(undefined4 *)(lVar7 + -8);
    lVar6 = param_3 - 1;
  }
  while (param_2 < lVar6) {
    lVar5 = lVar6 + -1 >> 1;
    uVar2 = *(undefined8 *)(*(longlong *)(param_5 + 0x4e0) + 0x180);
    lVar7 = param_1 + lVar5 * 0x18;
    iVar3 = FUN_14004ab60(uVar2,lVar7);
    iVar4 = FUN_14004ab60(uVar2,param_4);
    if (iVar4 <= iVar3) break;
    lVar6 = param_1 + lVar6 * 0x18;
    FUN_140004910(lVar6,lVar7);
    *(undefined4 *)(lVar6 + 0x10) = *(undefined4 *)(lVar7 + 0x10);
    lVar6 = lVar5;
  }
  param_1 = param_1 + lVar6 * 0x18;
  FUN_140004910(param_1,param_4);
  *(undefined4 *)(param_1 + 0x10) = *(undefined4 *)(param_4 + 0x10);
  return;
}


=== FUN_1400b4710 1400b4710

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400b4710(undefined8 *param_1,longlong param_2)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  undefined1 auStack_48 [32];
  undefined8 local_28;
  longlong *local_20;
  undefined4 local_18;
  ulonglong local_10;
  
  local_10 = DAT_1403f19c0 ^ (ulonglong)auStack_48;
  local_28 = *param_1;
  local_20 = (longlong *)param_1[1];
  *param_1 = 0;
  param_1[1] = 0;
  local_18 = *(undefined4 *)(param_1 + 2);
  FUN_140004910();
  *(undefined4 *)(param_1 + 2) = *(undefined4 *)(param_2 + 0x10);
  FUN_140004910(param_2,&local_28);
  plVar5 = local_20;
  *(undefined4 *)(param_2 + 0x10) = local_18;
  if (local_20 != (longlong *)0x0) {
    LOCK();
    plVar1 = local_20 + 1;
    lVar4 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*local_20)(local_20);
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


=== FUN_1400b47c0 1400b47c0

void FUN_1400b47c0(undefined8 param_1,undefined8 param_2,undefined8 param_3,longlong param_4)

{
  undefined8 uVar1;
  int iVar2;
  int iVar3;
  
  uVar1 = *(undefined8 *)(*(longlong *)(param_4 + 0x4e0) + 0x180);
  iVar2 = FUN_14004ab60(uVar1);
  iVar3 = FUN_14004ab60(uVar1,param_1);
  if (iVar2 < iVar3) {
    FUN_1400b4710(param_2,param_1);
  }
  uVar1 = *(undefined8 *)(*(longlong *)(param_4 + 0x4e0) + 0x180);
  iVar2 = FUN_14004ab60(uVar1,param_3);
  iVar3 = FUN_14004ab60(uVar1,param_2);
  if (iVar2 < iVar3) {
    FUN_1400b4710(param_3,param_2);
    uVar1 = *(undefined8 *)(*(longlong *)(param_4 + 0x4e0) + 0x180);
    iVar2 = FUN_14004ab60(uVar1,param_2);
    iVar3 = FUN_14004ab60(uVar1,param_1);
    if (iVar2 < iVar3) {
      FUN_1400b4710(param_2,param_1);
    }
  }
  return;
}


=== FUN_1400b48a0 1400b48a0

undefined ** FUN_1400b48a0(void)

{
  return &PTR_s_CPaneWaveform_140392280;
}


=== FUN_1400b48b0 1400b48b0

undefined8 FUN_1400b48b0(void)

{
  return 0x140392208;
}


=== FUN_1400b48c0 1400b48c0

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


=== FUN_1400b4930 1400b4930

void FUN_1400b4930(longlong *param_1,char param_2)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  undefined8 local_18;
  longlong *local_10;
  
  param_1[0xb9] = 0;
  param_1[0xba] = 0;
  plVar4 = (longlong *)param_1[0xbc];
  param_1[0xbb] = 0;
  param_1[0xbc] = 0;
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
  if (param_2 == '\0') {
    plVar4 = (longlong *)FUN_14010423c();
    if (plVar4 != (longlong *)0x0) {
      lVar5 = (**(code **)(*plVar4 + 0xe8))(plVar4);
      if (lVar5 != 0) {
        lVar5 = FUN_14014f27c(lVar5);
        if ((lVar5 != 0) && (*(longlong *)(lVar5 + 0xe8) != 0)) {
          param_1[0xb9] = *(longlong *)(lVar5 + 0xe8);
          param_1[0xba] = lVar5;
          if (*(longlong *)(lVar5 + 0x100) != 0) {
            LOCK();
            piVar2 = (int *)(*(longlong *)(lVar5 + 0x100) + 8);
            *piVar2 = *piVar2 + 1;
            UNLOCK();
          }
          local_18 = *(undefined8 *)(lVar5 + 0xf8);
          local_10 = *(longlong **)(lVar5 + 0x100);
          FUN_140004910(param_1 + 0xbb,&local_18);
          plVar4 = local_10;
          if (local_10 != (longlong *)0x0) {
            LOCK();
            plVar1 = local_10 + 1;
            lVar5 = *plVar1;
            *(int *)plVar1 = (int)*plVar1 + -1;
            UNLOCK();
            if ((int)lVar5 == 1) {
              (**(code **)*local_10)(local_10);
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
          (**(code **)(*param_1 + 0x748))(param_1);
        }
      }
    }
  }
  return;
}


=== FUN_1400b4aa0 1400b4aa0

void FUN_1400b4aa0(longlong param_1)

{
                    /* WARNING: Could not recover jumptable at 0x0001400b4aaa. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (**(code **)(*(longlong *)(param_1 + 0x4e0) + 0x2d0))();
  return;
}


=== FUN_1400b4ac0 1400b4ac0

undefined ** FUN_1400b4ac0(void)

{
  return &PTR_s_CPaneWaveformRenderTarget_140391a80;
}


=== FUN_1400b4ad0 1400b4ad0

undefined8 FUN_1400b4ad0(void)

{
  return 0x140391910;
}


=== FUN_1400b4ae0 1400b4ae0

undefined8 FUN_1400b4ae0(undefined8 param_1,ulonglong param_2)

{
  FUN_1400b4b30();
  if ((param_2 & 1) != 0) {
    if ((param_2 & 4) == 0) {
      FUN_1400f3180();
      return param_1;
    }
    _guard_check_icall(param_1,0x350);
  }
  return param_1;
}


=== FUN_1400b4b30 1400b4b30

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


=== FUN_1400b4bb0 1400b4bb0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1400b4bb0(longlong param_1,longlong *param_2)

{
  int *piVar1;
  longlong lVar2;
  float fVar3;
  bool bVar4;
  longlong *plVar5;
  int iVar6;
  int iVar7;
  uint uVar8;
  uint uVar9;
  undefined8 uVar10;
  undefined8 uVar11;
  undefined8 *puVar12;
  longlong *plVar13;
  longlong lVar14;
  ulonglong uVar15;
  int iVar16;
  longlong lVar17;
  undefined1 *puVar18;
  uint uVar19;
  int iVar20;
  undefined8 uVar21;
  ulonglong uVar22;
  ulonglong uVar23;
  longlong lVar24;
  int iVar25;
  longlong lVar26;
  uint uVar27;
  uint uVar28;
  int iVar29;
  double dVar30;
  undefined8 uVar31;
  undefined8 extraout_XMM0_Qb;
  float fVar32;
  float fVar33;
  double dVar34;
  double dVar35;
  undefined1 auVar36 [16];
  undefined8 *puVar37;
  undefined1 auVar38 [16];
  double dVar39;
  float fVar40;
  float fVar41;
  undefined1 auVar42 [16];
  undefined1 auVar43 [16];
  float fVar44;
  double dVar45;
  undefined1 auVar46 [16];
  undefined1 auVar47 [16];
  float fVar48;
  double dVar49;
  double dVar50;
  undefined1 auVar51 [16];
  float fVar52;
  undefined4 uVar53;
  undefined1 auStack_3e8 [32];
  ulonglong local_3c8;
  undefined8 local_3c0;
  char local_3b8;
  uint local_3b4;
  longlong local_3b0;
  uint local_3a8;
  int local_3a4;
  int local_3a0;
  int local_39c;
  ulonglong local_398;
  double local_390;
  ulonglong local_388;
  ulonglong local_380;
  undefined8 local_378;
  float local_370;
  float local_36c;
  undefined8 local_368;
  undefined8 uStack_360;
  undefined1 local_358 [16];
  undefined8 local_348;
  undefined8 uStack_340;
  undefined8 local_338;
  int local_330;
  undefined8 local_328;
  undefined8 local_320;
  longlong local_318;
  undefined8 *local_310;
  longlong local_308;
  undefined8 local_300;
  longlong *local_2f8;
  longlong *local_2f0;
  longlong *local_2e8;
  undefined1 local_2e0 [8];
  undefined8 *puStack_2d8;
  undefined8 *local_2d0;
  undefined1 local_2c0 [16];
  undefined8 *local_2b0;
  undefined1 local_2a8 [16];
  undefined8 *local_298;
  ulonglong local_290;
  undefined1 local_288 [16];
  undefined8 *local_278;
  undefined8 local_270;
  undefined1 local_268 [32];
  int local_248;
  int local_244;
  ulonglong local_e8;
  
  local_e8 = DAT_1403f19c0 ^ (ulonglong)auStack_3e8;
  uVar27 = 0;
  local_3b4 = 0;
  local_3a8 = 0;
  if (*(longlong *)(param_1 + 0xe8) == 0) {
    return;
  }
  lVar14 = *(longlong *)(param_1 + 0xf8);
  if (lVar14 == 0) {
    return;
  }
  lVar17 = *(longlong *)(param_1 + 0xf0) + 0x108;
  if (lVar17 == 0) {
    return;
  }
  local_3b0 = param_1;
  local_2f0 = param_2;
  FUN_1402d2e00(local_268,0,0x180);
  FUN_1400b65a0(local_268,lVar14);
  local_368 = 0;
  uStack_360 = 0;
  local_358 = ZEXT816(0);
  local_348 = 0;
  uStack_340 = 0;
  local_338 = 0;
  local_330 = 0;
  local_244 = *(int *)((longlong)param_2 + 0xc) - *(int *)((longlong)param_2 + 4);
  local_248 = (int)param_2[1] - (int)*param_2;
  if (local_244 < 1) goto LAB_1400b6506;
  FUN_14001b080(lVar17,local_268,&local_368);
  dVar39 = DAT_140398678;
  local_36c = 0.0;
  uVar23 = 0;
  local_380 = 0;
  iVar16 = 4;
  local_3a0 = 4;
  local_3a4 = 0;
  iVar7 = 0x780;
  plVar13 = (longlong *)0x0;
  local_2e8 = (longlong *)0x0;
  iVar29 = (int)local_338;
  iVar25 = 0;
  do {
    local_36c = (float)((uint)local_36c & 0xff);
    if (local_338._4_4_ < iVar25) {
      local_36c = 1.4013e-45;
    }
    lVar14 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x180);
    uVar22 = *(ulonglong *)(lVar14 + 0x370);
    if (uVar23 < (ulonglong)((longlong)(*(longlong *)(lVar14 + 0x378) - uVar22) >> 4)) {
      lVar14 = *(longlong *)((longlong)plVar13 + uVar22);
      if (*(int *)(lVar14 + 0x20) == local_3a4) {
        iVar16 = *(int *)(lVar14 + 0x28);
        iVar6 = *(int *)(lVar14 + 0x24) * 0x780;
        iVar7 = iVar6 / iVar16;
        uVar22 = (longlong)iVar6 % (longlong)iVar16 & 0xffffffff;
        uVar23 = uVar23 + 1;
        plVar13 = plVar13 + 2;
        local_3a0 = iVar16;
        local_380 = uVar23;
        local_2e8 = plVar13;
      }
    }
    local_39c = iVar25 + iVar7;
    if (local_39c < iVar29) {
      uVar53 = DAT_140398620;
    }
    else {
      dVar45 = (double)local_330;
      dVar34 = (double)(iVar25 - iVar29) / dVar45;
      dVar49 = (double)local_368._4_4_;
      dVar50 = (double)uStack_360._4_4_;
      dVar34 = (double)FUN_1402a8ee4(dVar49 * dVar34 + (dVar39 - dVar34) * dVar50,uVar22);
      local_370 = (float)(int)dVar34;
      uVar31 = *(undefined8 *)(param_1 + 0x158);
      uVar21 = *(undefined8 *)(local_3b0 + 0x120);
      uVar10 = FUN_140105020(&local_388);
      uVar11 = FUN_140105020(&local_308);
      uVar53 = DAT_140398620;
      local_3c0 = 0;
      local_3c8 = CONCAT44(local_3c8._4_4_,DAT_140398620);
      FUN_140106710(uVar31,uVar11,uVar10,uVar21);
      puVar12 = (undefined8 *)FUN_1400f3188(0x20);
      local_310 = puVar12;
      if (puVar12 == (undefined8 *)0x0) {
        plVar13 = (longlong *)0x0;
        lVar14 = local_3b0;
      }
      else {
        *puVar12 = 0;
        puVar12[1] = 0;
        puVar12[2] = 0;
        puVar12[3] = 0;
        uVar23 = FUN_140105020(&local_318);
        local_398 = *(ulonglong *)(local_3b0 + 0x110);
        FUN_140005450(local_2e0,local_3a4 + 1);
        local_3a8 = uVar27 | 0x21;
        local_288 = ZEXT816(0);
        local_278 = (undefined8 *)0x0;
        local_270 = 0;
        FUN_140003b50(local_288,&DAT_1403484e0,1);
        local_3a8 = uVar27 | 0x33;
        FUN_140007f40(local_2a8);
        local_3a8 = uVar27 | 0x77;
        puVar18 = local_2a8;
        if (7 < local_290) {
          puVar18 = (undefined1 *)local_2a8._0_8_;
        }
        plVar13 = (longlong *)FUN_140101490();
        if (plVar13 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
          FUN_140005e10(0x80004005);
        }
        lVar14 = (**(code **)(*plVar13 + 0x18))(plVar13);
        local_390 = (double)(lVar14 + 0x18);
        if (puVar18 == (undefined1 *)0x0) {
          lVar14 = 0;
LAB_1400b4fa0:
          FUN_140005a10(&local_390,puVar18,lVar14);
        }
        else {
          if ((undefined1 *)0xffff < puVar18) {
            lVar14 = -1;
            do {
              lVar14 = lVar14 + 1;
            } while (*(short *)(puVar18 + lVar14 * 2) != 0);
            goto LAB_1400b4fa0;
          }
          FUN_140005890(&local_390,(ulonglong)puVar18 & 0xffff);
        }
        lVar14 = local_3b0;
        uVar27 = uVar27 | 0x7f;
        local_3c0 = CONCAT44(local_3c0._4_4_,1);
        local_3c8 = uVar23;
        local_3b4 = uVar27;
        local_3a8 = uVar27;
        plVar13 = (longlong *)
                  FUN_14010530c(puVar12,*(undefined8 *)(local_3b0 + 0x158),&local_390,local_398);
      }
      if ((uVar27 & 8) != 0) {
        uVar27 = uVar27 & 0xfffffff7;
        LOCK();
        piVar1 = (int *)((longlong)local_390 + -8);
        iVar29 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        local_3b4 = uVar27;
        if (iVar29 < 2) {
          (**(code **)(**(longlong **)((longlong)local_390 + -0x18) + 8))();
        }
      }
      if ((uVar27 & 4) != 0) {
        uVar27 = uVar27 & 0xfffffffb;
        local_3b4 = uVar27;
        FUN_140002a40(local_2a8);
      }
      if ((uVar27 & 2) != 0) {
        uVar27 = uVar27 & 0xfffffffd;
        local_3b4 = uVar27;
        FUN_140002a40(local_288);
      }
      if ((uVar27 & 1) != 0) {
        uVar27 = uVar27 & 0xfffffffe;
        local_3b4 = uVar27;
        FUN_140002a40(local_2e0);
      }
      (**(code **)(*(longlong *)plVar13[3] + 0x18))((longlong *)plVar13[3],0);
      uVar31 = *(undefined8 *)(lVar14 + 0x158);
      uVar21 = *(undefined8 *)(lVar14 + 0x118);
      uVar10 = FUN_140105020(&local_378);
      local_3c8 = local_3c8 & 0xffffffff00000000;
      FUN_14010686c(uVar31,uVar10,plVar13,uVar21);
      (**(code **)(*plVar13 + 8))(plVar13,1);
      iVar29 = local_3a0;
      uVar19 = 1;
      iVar6 = (int)(0x780 / (longlong)iVar16) / 2;
      if (iVar6 < iVar7) {
        do {
          dVar34 = (double)((iVar6 + iVar25) - (int)local_338) / dVar45;
          FUN_1402a8ee4(dVar49 * dVar34 + (dVar39 - dVar34) * dVar50);
          uVar31 = *(undefined8 *)(local_3b0 + 0x158);
          if ((uVar19 & 1) == 0) {
            uVar21 = *(undefined8 *)(local_3b0 + 0x128);
          }
          else {
            uVar21 = *(undefined8 *)(local_3b0 + 0x130);
          }
          uVar10 = FUN_140105020(&local_320);
          uVar11 = FUN_140105020(&local_328);
          local_3c0 = 0;
          local_3c8 = CONCAT44(local_3c8._4_4_,uVar53);
          FUN_140106710(uVar31,uVar11,uVar10,uVar21);
          uVar19 = uVar19 + 1;
          iVar6 = ((int)(uVar19 * 0x780) / iVar29) / 2;
        } while (iVar6 < iVar7);
        iVar16 = local_3a0;
        uVar27 = local_3b4;
      }
      param_1 = local_3b0;
      plVar13 = local_2e8;
      uVar23 = local_380;
      iVar29 = (int)local_338;
    }
    plVar5 = local_2f0;
    fVar48 = DAT_14039860c;
    local_3a4 = local_3a4 + 1;
    iVar25 = local_39c;
  } while (SUB41(local_36c,0) == '\0');
  uVar31 = *(undefined8 *)(param_1 + 0x158);
  uVar21 = *(undefined8 *)(local_3b0 + 0x128);
  uVar10 = FUN_140105020(&local_398,(float)((int)local_2f0[1] - (int)*local_2f0) * DAT_14039860c);
  uVar11 = FUN_140105020(&local_388,(float)((int)plVar5[1] - (int)*plVar5) * fVar48);
  uVar27 = 0;
  local_3c0 = 0;
  local_3c8 = CONCAT44(local_3c8._4_4_,uVar53);
  FUN_140106710(uVar31,uVar11,uVar10,uVar21);
  lVar14 = *(longlong *)(local_3b0 + 0xe8);
  lVar17 = local_3b0;
  if (*(longlong *)(lVar14 + 0x1d0) != *(longlong *)(lVar14 + 0x1d8)) {
    lVar26 = *(longlong *)(lVar14 + 0x1d8) - *(longlong *)(lVar14 + 0x1d0) >> 2;
    auVar51._8_8_ = 0;
    auVar51._0_8_ = DAT_140398708;
    local_2e8 = DAT_140398708;
    auVar46 = ZEXT816(0);
    local_3b4 = 0;
    lVar17 = *(longlong *)(lVar14 + 0x180);
    dVar34 = *(double *)(lVar17 + 0x140);
    local_308 = lVar26;
    dVar45 = (double)FUN_140048b30(lVar17,local_338._4_4_);
    local_310 = (undefined8 *)(dVar45 - dVar34);
    uVar23 = local_338 & 0xffffffff;
    dVar30 = (double)FUN_140048b30(lVar17,uVar23);
    uVar19 = DAT_1403989b0;
    fVar32 = DAT_140398850;
    fVar44 = DAT_140398808;
    dVar50 = DAT_140398750;
    dVar49 = DAT_1403986f8;
    dVar45 = DAT_140398650;
    dVar35 = (double)*(float *)(lVar14 + 0x1c0);
    dVar30 = dVar35 * (dVar30 - dVar34);
    local_3a0 = (int)(dVar30 + dVar30);
    iVar16 = (int)(dVar35 * (double)local_310 + dVar35 * (double)local_310);
    dVar35 = dVar35 * (double)CONCAT44((uint)((ulonglong)dVar34 >> 0x20) ^ _UNK_140398994,
                                       SUB84(dVar34,0) ^ _DAT_140398990);
    uVar28 = (uint)(dVar35 + dVar35);
    lVar17 = local_3b0;
    local_3a8 = uVar28;
    local_3a4 = iVar16;
    if (local_3a0 < iVar16) {
      uVar22 = (ulonglong)iVar16;
      lVar24 = (longlong)local_3a0;
      _local_2e0 = ZEXT816(0);
      local_380 = uVar22;
      local_318 = lVar24;
      if (*(int *)(*(longlong *)(local_3b0 + 0xf8) + 0x48) < 8) {
        local_278 = (undefined8 *)0x0;
        local_2b0 = (undefined8 *)0x0;
        local_298 = (undefined8 *)0x0;
        local_2d0 = (undefined8 *)0x0;
        local_388 = 0;
        local_398 = 0;
        puVar12 = local_310;
        dVar39 = DAT_140398678;
        local_2c0 = _local_2e0;
        local_2a8 = _local_2e0;
        local_288 = _local_2e0;
LAB_1400b5400:
        lVar2 = *(longlong *)(lVar14 + 0x180);
        if (local_388 <
            (ulonglong)(*(longlong *)(lVar2 + 0x360) - *(longlong *)(lVar2 + 0x358) >> 4)) {
          local_39c = *(int *)(*(longlong *)(*(longlong *)(lVar2 + 0x358) + local_398) + 0x20);
          auVar46._0_8_ =
               auVar46._0_8_ +
               ((double)(int)(local_39c - uVar27) / DAT_140398750) /
               ((auVar51._0_8_ * DAT_140398650) / DAT_1403986f8);
        }
        else {
          auVar46._0_8_ = (double)puVar12 + *(double *)(lVar2 + 0x140);
          auVar46._8_8_ = 0;
          local_39c = local_338._4_4_;
        }
        local_390 = auVar46._0_8_;
        if ((int)uVar27 < local_39c) {
          dVar34 = (double)*(float *)(lVar14 + 0x1c0) * (local_390 - *(double *)(lVar2 + 0x140));
          uVar8 = (uint)(dVar34 + dVar34);
          uVar9 = (uint)lVar26;
          if ((int)uVar8 < (int)local_308) {
            uVar9 = uVar8;
          }
          local_36c = (float)local_330;
          dVar45 = (double)((float)(local_39c - (int)uVar23) / local_36c);
          dVar34 = (double)((float)(int)(uVar27 - (int)uVar23) / local_36c);
          local_370 = (float)uStack_360._4_4_;
          local_2f0 = (longlong *)CONCAT44(local_2f0._4_4_,(float)local_368._4_4_);
          iVar16 = (int)((float)(int)(uVar9 - uVar28) /
                        ((float)((dVar39 - dVar34) * (double)uStack_360._4_4_ +
                                dVar34 * (double)local_368._4_4_) -
                        (float)((dVar39 - dVar45) * (double)uStack_360._4_4_ +
                               dVar45 * (double)local_368._4_4_)));
          local_2f8 = (longlong *)CONCAT44(local_2f8._4_4_,iVar16);
          iVar29 = ((int)((iVar16 >> 0x1f & 0x3ffU) + iVar16) >> 10) + 1;
          lVar14 = (longlong)(int)local_3a8;
          local_3b8 = '\0';
          if (((local_3a0 <= (int)uVar9) && ((int)local_3a8 <= local_3a4)) &&
             ((int)local_3a8 < (int)uVar9)) {
            uVar27 = local_3a8;
            do {
              if (local_3b8 != '\0') goto LAB_1400b5a5a;
              fVar48 = 0.0;
              auVar38 = ZEXT816(0);
              auVar36 = ZEXT816(0);
              auVar42 = ZEXT816(0);
              uVar28 = uVar9;
              if ((int)(uVar27 + iVar16) < (int)uVar9) {
                uVar28 = uVar27 + iVar16;
              }
              uVar23 = 0;
              uVar15 = 0;
              fVar40 = fVar44;
              fVar52 = fVar32;
              if (lVar14 < (int)uVar28) {
                do {
                  if ((longlong)uVar22 < lVar14) {
                    local_3b8 = '\x01';
                    break;
                  }
                  if ((lVar24 <= lVar14) && (-1 < lVar14)) {
                    fVar33 = *(float *)(*(longlong *)(*(longlong *)(lVar17 + 0xe8) + 0x1d0) +
                                       lVar14 * 4);
                    if (0.0 <= fVar33) {
                      auVar36._0_4_ = auVar36._0_4_ + fVar33;
                      auVar42._0_4_ = auVar42._0_4_ + fVar33 * fVar33;
                      uVar15 = uVar15 + 1;
                    }
                    else {
                      fVar48 = fVar48 + fVar33;
                      auVar38._0_4_ = auVar38._0_4_ + fVar33 * fVar33;
                      uVar23 = uVar23 + 1;
                    }
                    if (fVar33 <= fVar40) {
                      fVar40 = fVar33;
                    }
                    if (fVar52 <= fVar33) {
                      fVar52 = fVar33;
                    }
                  }
                  uVar27 = uVar27 + iVar29;
                  lVar14 = lVar14 + iVar29;
                } while (lVar14 < (int)uVar28);
                if (uVar23 == 0) {
                  if (uVar15 == 0) goto LAB_1400b59b2;
                  fVar48 = 0.0;
                }
                else if ((longlong)uVar23 < 0) {
                  fVar48 = fVar48 / (float)uVar23 + fVar48 / (float)uVar23;
                }
                else {
                  fVar48 = fVar48 / (float)(longlong)uVar23 + fVar48 / (float)(longlong)uVar23;
                }
                if (fVar48 <= fVar40) {
                  fVar48 = fVar40;
                }
                if (uVar15 == 0) {
                  fVar33 = 0.0;
                }
                else if ((longlong)uVar15 < 0) {
                  fVar33 = auVar36._0_4_ / (float)uVar15;
                  fVar33 = fVar33 + fVar33;
                }
                else {
                  fVar33 = auVar36._0_4_ / (float)(longlong)uVar15;
                  fVar33 = fVar33 + fVar33;
                }
                fVar3 = fVar52;
                if (fVar33 <= fVar52) {
                  fVar3 = fVar33;
                }
                if (uVar23 == 0) {
                  auVar47 = ZEXT816(0);
                }
                else {
                  fVar33 = auVar38._0_4_ / (float)uVar23;
                  if (fVar33 < 0.0) {
                    uVar31 = FUN_1402d1fc8();
                    auVar47._0_4_ = (uint)uVar31 ^ uVar19;
                    auVar47._4_4_ = (undefined4)((ulonglong)uVar31 >> 0x20);
                    auVar47._8_4_ = (int)extraout_XMM0_Qb;
                    auVar47._12_4_ = (int)((ulonglong)extraout_XMM0_Qb >> 0x20);
                  }
                  else {
                    auVar47 = ZEXT416((uint)SQRT(fVar33) ^ uVar19);
                  }
                }
                if (auVar47._0_4_ <= fVar40) {
                  auVar47._0_4_ = (uint)fVar40;
                }
                if (uVar15 == 0) {
                  fVar40 = 0.0;
                }
                else {
                  fVar40 = auVar42._0_4_ / (float)uVar15;
                  if (fVar40 < 0.0) {
                    fVar40 = (float)FUN_1402d1fc8();
                  }
                  else {
                    fVar40 = SQRT(fVar40);
                  }
                }
                fVar33 = DAT_14039860c;
                if (fVar40 <= fVar52) {
                  fVar52 = fVar40;
                }
                dVar39 = (double)(((float)(int)uVar27 - (float)(int)local_3a8) /
                                 ((float)(int)uVar9 - (float)(int)local_3a8));
                dVar39 = (double)(((float)((DAT_140398678 - dVar39) * (double)(int)local_3b4 +
                                          (double)local_39c * dVar39) - (float)(int)local_338) /
                                 local_36c);
                fVar41 = (float)((DAT_140398678 - dVar39) * (double)local_370 +
                                (double)local_2f0._0_4_ * dVar39);
                fVar40 = (float)((int)plVar5[1] - (int)*plVar5) * DAT_14039860c;
                fVar40 = fVar40 * fVar48 + fVar40;
                local_300 = CONCAT44(fVar41,fVar40);
                if ((undefined8 *)local_288._8_8_ == local_278) {
                  FUN_140020ea0(local_288,local_288._8_8_,&local_300);
                }
                else {
                  local_300 = CONCAT44(fVar41,fVar40);
                  *(undefined8 *)local_288._8_8_ = local_300;
                  local_288._8_8_ = (undefined8 *)(local_288._8_8_ + 8);
                }
                fVar48 = (float)((int)plVar5[1] - (int)*plVar5) * fVar33;
                fVar48 = fVar48 * fVar3 + fVar48;
                local_328 = CONCAT44(fVar41,fVar48);
                if ((undefined8 *)local_2c0._8_8_ == local_2b0) {
                  FUN_140020ea0(local_2c0,local_2c0._8_8_,&local_328);
                }
                else {
                  local_328 = CONCAT44(fVar41,fVar48);
                  *(undefined8 *)local_2c0._8_8_ = local_328;
                  local_2c0._8_8_ = (undefined8 *)(local_2c0._8_8_ + 8);
                }
                fVar48 = (float)((int)plVar5[1] - (int)*plVar5) * fVar33;
                fVar48 = fVar48 * auVar47._0_4_ + fVar48;
                local_320 = CONCAT44(fVar41,fVar48);
                if ((undefined8 *)local_2a8._8_8_ == local_298) {
                  FUN_140020ea0(local_2a8,local_2a8._8_8_,&local_320);
                }
                else {
                  local_320 = CONCAT44(fVar41,fVar48);
                  *(undefined8 *)local_2a8._8_8_ = local_320;
                  local_2a8._8_8_ = (undefined8 *)(local_2a8._8_8_ + 8);
                }
                fVar33 = (float)((int)plVar5[1] - (int)*plVar5) * fVar33;
                fVar33 = fVar33 * fVar52 + fVar33;
                local_378 = CONCAT44(fVar41,fVar33);
                if (puStack_2d8 == local_2d0) {
                  FUN_140020ea0(local_2e0,puStack_2d8,&local_378);
                }
                else {
                  local_378 = CONCAT44(fVar41,fVar33);
                  *puStack_2d8 = local_378;
                  puStack_2d8 = puStack_2d8 + 1;
                }
                uVar22 = local_380;
                lVar24 = local_318;
                lVar17 = local_3b0;
              }
LAB_1400b59b2:
              if ((int)uVar9 <= (int)uVar27) goto code_r0x0001400b59be;
              iVar16 = (int)local_2f8;
            } while( true );
          }
          goto LAB_1400b59ec;
        }
        goto LAB_1400b5a01;
      }
      local_2d0 = (undefined8 *)0x0;
      local_398 = 0;
      local_388 = 0;
      puStack_2d8 = (undefined8 *)0x0;
      puVar12 = puStack_2d8;
      puVar37 = local_310;
      do {
        lVar24 = *(longlong *)(lVar14 + 0x180);
        if (local_398 <
            (ulonglong)(*(longlong *)(lVar24 + 0x360) - *(longlong *)(lVar24 + 0x358) >> 4)) {
          iVar29 = *(int *)(*(longlong *)(local_388 + *(longlong *)(lVar24 + 0x358)) + 0x20);
          local_390 = auVar46._0_8_ +
                      ((double)(int)(iVar29 - uVar27) / dVar50) /
                      ((auVar51._0_8_ * dVar45) / dVar49);
        }
        else {
          local_390 = (double)puVar37 + *(double *)(lVar24 + 0x140);
          iVar29 = local_338._4_4_;
        }
        if ((int)uVar27 < iVar29) {
          dVar34 = (double)*(float *)(lVar14 + 0x1c0) * (local_390 - *(double *)(lVar24 + 0x140));
          uVar9 = (uint)(dVar34 + dVar34);
          uVar19 = (uint)lVar26;
          if ((int)uVar9 < (int)(uint)lVar26) {
            uVar19 = uVar9;
          }
          fVar44 = (float)local_330;
          dVar34 = (double)((float)(int)(uVar27 - (int)local_338) / fVar44);
          dVar30 = (double)((float)(iVar29 - (int)local_338) / fVar44);
          iVar7 = uStack_360._4_4_;
          iVar25 = local_368._4_4_;
          iVar6 = (int)((float)(int)(uVar19 - uVar28) /
                       ((float)((dVar39 - dVar34) * (double)uStack_360._4_4_ +
                               dVar34 * (double)local_368._4_4_) -
                       (float)((dVar39 - dVar30) * (double)uStack_360._4_4_ +
                              dVar30 * (double)local_368._4_4_)));
          local_2f8 = (longlong *)CONCAT44(local_2f8._4_4_,iVar6);
          iVar20 = ((int)((iVar6 >> 0x1f & 0x3ffU) + iVar6) >> 10) + 1;
          bVar4 = false;
          if (((local_3a0 <= (int)uVar19) && ((int)uVar28 <= iVar16)) && ((int)uVar28 < (int)uVar19)
             ) {
            lVar14 = (longlong)(int)uVar28;
            do {
              if (bVar4) break;
              auVar43 = ZEXT816(0);
              uVar27 = uVar19;
              if ((int)(uVar28 + iVar6) < (int)uVar19) {
                uVar27 = uVar28 + iVar6;
              }
              uVar23 = 0;
              if (lVar14 < (int)uVar27) {
                do {
                  if ((longlong)local_380 < lVar14) {
                    bVar4 = true;
                    break;
                  }
                  if ((local_318 <= lVar14) && (-1 < lVar14)) {
                    auVar43._0_4_ =
                         auVar43._0_4_ +
                         *(float *)(*(longlong *)(*(longlong *)(lVar17 + 0xe8) + 0x1d0) + lVar14 * 4
                                   );
                    uVar23 = uVar23 + 1;
                  }
                  uVar28 = uVar28 + iVar20;
                  lVar14 = lVar14 + iVar20;
                } while (lVar14 < (int)uVar27);
                if (uVar23 != 0) {
                  dVar34 = (double)(((float)(int)uVar28 - (float)(int)local_3a8) /
                                   ((float)(int)uVar19 - (float)(int)local_3a8));
                  dVar34 = (double)(((float)((dVar39 - dVar34) * (double)(int)local_3b4 +
                                            (double)iVar29 * dVar34) - (float)(int)local_338) /
                                   fVar44);
                  fVar40 = (float)((dVar39 - dVar34) * (double)iVar7 + (double)iVar25 * dVar34);
                  fVar32 = (float)((int)local_2f0[1] - (int)*local_2f0) * fVar48;
                  fVar32 = (auVar43._0_4_ / (float)uVar23) * fVar32 + fVar32;
                  local_378 = CONCAT44(fVar40,fVar32);
                  if (puVar12 == local_2d0) {
                    FUN_140020ea0(local_2e0,puVar12,&local_378);
                    puVar12 = puStack_2d8;
                    lVar17 = local_3b0;
                  }
                  else {
                    local_378 = CONCAT44(fVar40,fVar32);
                    *puVar12 = local_378;
                    puVar12 = (undefined8 *)((longlong)puStack_2d8 + 8);
                    puStack_2d8 = puVar12;
                  }
                }
              }
              iVar6 = (int)local_2f8;
            } while ((int)uVar28 < (int)uVar19);
            iVar16 = local_3a4;
          }
          auVar51._8_8_ = 0;
          auVar51._0_8_ = local_2e8;
          lVar26 = local_308;
          uVar28 = uVar19;
          uVar27 = local_3b4;
          puVar37 = local_310;
          local_3a8 = uVar19;
        }
        lVar14 = *(longlong *)(lVar17 + 0xe8);
        lVar24 = *(longlong *)(*(longlong *)(lVar14 + 0x180) + 0x358);
        uVar23 = *(longlong *)(*(longlong *)(lVar14 + 0x180) + 0x360) - lVar24 >> 4;
        if (local_398 < uVar23) {
          lVar24 = *(longlong *)(lVar24 + local_388);
          uVar27 = *(uint *)(lVar24 + 0x20);
          local_2e8 = *(longlong **)(lVar24 + 0x28);
          auVar51._8_8_ = 0;
          auVar51._0_8_ = local_2e8;
          local_3b4 = uVar27;
        }
        local_398 = local_398 + 1;
        local_388 = local_388 + 0x10;
        auVar46._8_8_ = 0;
        auVar46._0_8_ = local_390;
      } while (local_398 <= uVar23);
      if ((longlong)puVar12 - (longlong)local_2e0 >> 3 != 0) {
        local_2e8 = (longlong *)0x0;
        local_2f8 = (longlong *)0x0;
        lVar14 = FUN_140105a08();
        FUN_140106aec(lVar14,0,0);
        (**(code **)(**(longlong **)(lVar14 + 0x18) + 0x50))
                  (*(longlong **)(lVar14 + 0x18),&local_2e8);
        if (local_2e8 != (longlong *)0x0) {
          (**(code **)(*local_2e8 + 0x88))(local_2e8,&local_2f8);
          if (local_2f8 != (longlong *)0x0) {
            (**(code **)(*local_2f8 + 0x28))(local_2f8,*(undefined8 *)local_2e0,1);
            (**(code **)(*local_2f8 + 0x30))
                      (local_2f8,(longlong)local_2e0 + 8,
                       (int)((longlong)puStack_2d8 - (longlong)local_2e0 >> 3) + -1);
            (**(code **)(*local_2f8 + 0x40))(local_2f8,0);
            (**(code **)(*local_2f8 + 0x48))();
            plVar13 = *(longlong **)(*(longlong *)(local_3b0 + 0x158) + 8);
            local_3c8 = 0;
            (**(code **)(*plVar13 + 0xb0))
                      (plVar13,local_2e8,*(undefined8 *)(*(longlong *)(local_3b0 + 0x140) + 0x28));
            (**(code **)(*local_2f8 + 0x10))();
            local_2f8 = (longlong *)0x0;
          }
          (**(code **)(*local_2e8 + 0x10))();
        }
        lVar17 = local_3b0;
      }
      if (local_2e0 == (undefined1  [8])0x0) {
        uVar53 = DAT_140398620;
      }
      else {
        uVar23 = ((longlong)local_2d0 - (longlong)local_2e0 >> 3) * 8;
        if (0xfff < uVar23) {
          if (0x1f < ((longlong)local_2e0 - *(longlong *)((longlong)local_2e0 + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
            FUN_1402a2d34(*(longlong *)((longlong)local_2e0 + -8),uVar23 + 0x27);
          }
        }
        FUN_140004c40();
        lVar17 = local_3b0;
        uVar53 = DAT_140398620;
      }
    }
  }
LAB_1400b6360:
  lVar14 = *(longlong *)(lVar17 + 0xf8);
  if (*(char *)(lVar14 + 0x30) == '\0') {
    iVar16 = *(int *)(lVar14 + 0x28);
    if (((int)local_338 <= iVar16) && (iVar16 <= local_338._4_4_)) {
      dVar34 = (double)(iVar16 - (int)local_338) / (double)local_330;
      dVar39 = (double)local_368._4_4_ * dVar34;
      goto LAB_1400b6415;
    }
  }
  else {
    iVar16 = *(int *)(lVar14 + 0x2c);
    if (((int)local_338 <= iVar16) && (iVar16 <= local_338._4_4_)) {
      dVar39 = (double)(uStack_360 >> 0x20);
      dVar34 = (double)local_368._4_4_ * ((double)(iVar16 - (int)local_338) / (double)local_330);
LAB_1400b6415:
      FUN_1402a8ee4(local_338 & 0xffffffff,dVar39,dVar34);
      uVar31 = *(undefined8 *)(local_3b0 + 0x158);
      uVar21 = *(undefined8 *)(local_3b0 + 0x138);
      uVar10 = FUN_140105020(&local_398);
      uVar11 = FUN_140105020(&local_388);
      local_3c0 = 0;
      local_3c8 = CONCAT44(local_3c8._4_4_,uVar53);
      FUN_140106710(uVar31,uVar11,uVar10,uVar21);
      lVar17 = local_3b0;
    }
  }
  if (*(char *)(lVar17 + 0x164) != '\0') {
    uVar31 = *(undefined8 *)(lVar17 + 0x158);
    uVar21 = *(undefined8 *)(lVar17 + 0x150);
    uVar10 = FUN_140105020(&local_398);
    uVar11 = FUN_140105020(&local_388);
    local_3c0 = 0;
    local_3c8 = CONCAT44(local_3c8._4_4_,uVar53);
    FUN_140106710(uVar31,uVar11,uVar10,uVar21);
  }
LAB_1400b6506:
  FUN_1400b0fb0(local_268);
  return;
code_r0x0001400b59be:
  if (local_3b8 != '\0') goto LAB_1400b5a5a;
  auVar46._8_8_ = 0;
  auVar46._0_8_ = local_390;
  auVar51._8_8_ = 0;
  auVar51._0_8_ = local_2e8;
  uVar23 = local_338 & 0xffffffff;
  dVar39 = DAT_140398678;
LAB_1400b59ec:
  lVar26 = local_308;
  uVar28 = uVar9;
  uVar27 = local_3b4;
  puVar12 = local_310;
  local_3a8 = uVar9;
LAB_1400b5a01:
  lVar14 = *(longlong *)(lVar17 + 0xe8);
  lVar2 = *(longlong *)(*(longlong *)(lVar14 + 0x180) + 0x358);
  uVar15 = *(longlong *)(*(longlong *)(lVar14 + 0x180) + 0x360) - lVar2 >> 4;
  if (local_388 < uVar15) {
    lVar2 = *(longlong *)(local_398 + lVar2);
    uVar27 = *(uint *)(lVar2 + 0x20);
    local_2e8 = *(longlong **)(lVar2 + 0x28);
    auVar51._8_8_ = 0;
    auVar51._0_8_ = local_2e8;
    local_3b4 = uVar27;
  }
  local_388 = local_388 + 1;
  local_398 = local_398 + 0x10;
  if (uVar15 < local_388) goto LAB_1400b5a5a;
  goto LAB_1400b5400;
LAB_1400b5a5a:
  if ((longlong)(local_2c0._8_8_ - local_2c0._0_8_) >> 3 != 0) {
    FUN_1400202e0(local_2c0,local_2c0._8_8_,local_288._8_8_,
                  (longlong)(local_288._8_8_ - local_288._0_8_) >> 3);
    FUN_1400202e0(local_2e0,puStack_2d8,local_2a8._8_8_,
                  (longlong)(local_2a8._8_8_ - local_2a8._0_8_) >> 3);
    local_2f0 = (longlong *)0x0;
    local_2f8 = (longlong *)0x0;
    lVar14 = FUN_140105a08();
    FUN_140106aec(lVar14,0,0);
    (**(code **)(**(longlong **)(lVar14 + 0x18) + 0x50))(*(longlong **)(lVar14 + 0x18),&local_2f0);
    if (local_2f0 != (longlong *)0x0) {
      (**(code **)(*local_2f0 + 0x88))(local_2f0,&local_2f8);
      if (local_2f8 != (longlong *)0x0) {
        (**(code **)(*local_2f8 + 0x28))(local_2f8,*(undefined8 *)local_2c0._0_8_,0);
        (**(code **)(*local_2f8 + 0x30))
                  (local_2f8,local_2c0._0_8_ + 8,
                   (int)((longlong)(local_2c0._8_8_ - local_2c0._0_8_) >> 3) + -1);
        (**(code **)(*local_2f8 + 0x40))(local_2f8,1);
        (**(code **)(*local_2f8 + 0x48))();
        plVar13 = *(longlong **)(*(longlong *)(local_3b0 + 0x158) + 8);
        (**(code **)(*plVar13 + 0xb8))
                  (plVar13,local_2f0,*(undefined8 *)(*(longlong *)(local_3b0 + 0x140) + 0x28),0);
        (**(code **)(*local_2f8 + 0x10))();
        local_2f8 = (longlong *)0x0;
      }
      (**(code **)(*local_2f0 + 0x10))();
      local_2f0 = (longlong *)0x0;
    }
    lVar14 = FUN_140105a08();
    FUN_140106aec(lVar14,0,0);
    (**(code **)(**(longlong **)(lVar14 + 0x18) + 0x50))(*(longlong **)(lVar14 + 0x18),&local_2f0);
    if (local_2f0 != (longlong *)0x0) {
      (**(code **)(*local_2f0 + 0x88))(local_2f0,&local_2f8);
      if (local_2f8 != (longlong *)0x0) {
        (**(code **)(*local_2f8 + 0x28))(local_2f8,*(undefined8 *)local_2e0,0);
        (**(code **)(*local_2f8 + 0x30))
                  (local_2f8,(longlong)local_2e0 + 8,
                   (int)((longlong)puStack_2d8 - (longlong)local_2e0 >> 3) + -1);
        (**(code **)(*local_2f8 + 0x40))(local_2f8,1);
        (**(code **)(*local_2f8 + 0x48))();
        plVar13 = *(longlong **)(*(longlong *)(local_3b0 + 0x158) + 8);
        (**(code **)(*plVar13 + 0xb8))
                  (plVar13,local_2f0,*(undefined8 *)(*(longlong *)(local_3b0 + 0x148) + 0x28),0);
        (**(code **)(*local_2f8 + 0x10))();
        local_2f8 = (longlong *)0x0;
      }
      (**(code **)(*local_2f0 + 0x10))();
    }
  }
  if (local_2e0 != (undefined1  [8])0x0) {
    uVar23 = ((longlong)local_2d0 - (longlong)local_2e0 >> 3) * 8;
    if (0xfff < uVar23) {
      if (0x1f < ((longlong)local_2e0 - *(longlong *)((longlong)local_2e0 + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(*(longlong *)((longlong)local_2e0 + -8),uVar23 + 0x27);
      }
    }
    FUN_140004c40();
    _local_2e0 = ZEXT816(0);
    local_2d0 = (undefined8 *)0x0;
  }
  if (local_2a8._0_8_ != 0) {
    uVar23 = ((longlong)local_298 - local_2a8._0_8_ >> 3) * 8;
    if (0xfff < uVar23) {
      if (0x1f < (local_2a8._0_8_ - *(longlong *)(local_2a8._0_8_ + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(*(longlong *)(local_2a8._0_8_ + -8),uVar23 + 0x27);
      }
    }
    FUN_140004c40();
    local_2a8 = ZEXT816(0);
    local_298 = (undefined8 *)0x0;
  }
  if (local_2c0._0_8_ != 0) {
    uVar23 = ((longlong)local_2b0 - local_2c0._0_8_ >> 3) * 8;
    if (0xfff < uVar23) {
      if (0x1f < (local_2c0._0_8_ - *(longlong *)(local_2c0._0_8_ + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(*(longlong *)(local_2c0._0_8_ + -8),uVar23 + 0x27);
      }
    }
    FUN_140004c40();
    local_2c0 = ZEXT816(0);
    local_2b0 = (undefined8 *)0x0;
  }
  if (local_288._0_8_ != 0) {
    uVar23 = ((longlong)local_278 - local_288._0_8_ >> 3) * 8;
    if (0xfff < uVar23) {
      if (0x1f < (local_288._0_8_ - *(longlong *)(local_288._0_8_ + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(*(longlong *)(local_288._0_8_ + -8),uVar23 + 0x27);
      }
    }
    FUN_140004c40();
  }
  lVar17 = local_3b0;
  uVar53 = DAT_140398620;
  goto LAB_1400b6360;
}


