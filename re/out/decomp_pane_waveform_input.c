=== FUN_1400b65a0 1400b65a0

undefined8 *
FUN_1400b65a0(undefined8 *param_1,undefined8 *param_2,undefined8 param_3,undefined8 param_4)

{
  int *piVar1;
  longlong lVar2;
  longlong lVar3;
  undefined4 uVar4;
  undefined4 uVar5;
  undefined4 uVar6;
  undefined8 uVar7;
  longlong lVar8;
  undefined8 *puVar9;
  
  *param_1 = 0;
  param_1[1] = 0;
  if (param_2[1] != 0) {
    LOCK();
    piVar1 = (int *)(param_2[1] + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  *param_1 = *param_2;
  param_1[1] = param_2[1];
  *(undefined1 *)(param_1 + 2) = *(undefined1 *)(param_2 + 2);
  *(undefined1 *)((longlong)param_1 + 0x11) = *(undefined1 *)((longlong)param_2 + 0x11);
  *(undefined1 *)((longlong)param_1 + 0x12) = *(undefined1 *)((longlong)param_2 + 0x12);
  *(undefined4 *)((longlong)param_1 + 0x14) = *(undefined4 *)((longlong)param_2 + 0x14);
  *(undefined4 *)(param_1 + 3) = *(undefined4 *)(param_2 + 3);
  *(undefined4 *)(param_1 + 4) = *(undefined4 *)(param_2 + 4);
  *(undefined4 *)((longlong)param_1 + 0x24) = *(undefined4 *)((longlong)param_2 + 0x24);
  *(undefined4 *)(param_1 + 5) = *(undefined4 *)(param_2 + 5);
  *(undefined4 *)((longlong)param_1 + 0x2c) = *(undefined4 *)((longlong)param_2 + 0x2c);
  *(undefined1 *)(param_1 + 6) = *(undefined1 *)(param_2 + 6);
  param_1[7] = param_2[7];
  *(undefined4 *)(param_1 + 8) = *(undefined4 *)(param_2 + 8);
  *(undefined4 *)((longlong)param_1 + 0x44) = *(undefined4 *)((longlong)param_2 + 0x44);
  *(undefined4 *)(param_1 + 9) = *(undefined4 *)(param_2 + 9);
  uVar7 = *(undefined8 *)((longlong)param_2 + 0x54);
  *(undefined8 *)((longlong)param_1 + 0x4c) = *(undefined8 *)((longlong)param_2 + 0x4c);
  *(undefined8 *)((longlong)param_1 + 0x54) = uVar7;
  *(undefined4 *)((longlong)param_1 + 0x5c) = *(undefined4 *)((longlong)param_2 + 0x5c);
  uVar4 = *(undefined4 *)((longlong)param_2 + 100);
  uVar5 = *(undefined4 *)(param_2 + 0xd);
  uVar6 = *(undefined4 *)((longlong)param_2 + 0x6c);
  *(undefined4 *)(param_1 + 0xc) = *(undefined4 *)(param_2 + 0xc);
  *(undefined4 *)((longlong)param_1 + 100) = uVar4;
  *(undefined4 *)(param_1 + 0xd) = uVar5;
  *(undefined4 *)((longlong)param_1 + 0x6c) = uVar6;
  *(undefined4 *)(param_1 + 0xe) = *(undefined4 *)(param_2 + 0xe);
  FUN_1400ad1d0(param_1 + 0xf,param_2 + 0xf,param_3,param_4,param_1);
  FUN_14004ff30(param_1 + 0x12,param_2 + 0x12);
  FUN_1400ad1d0(param_1 + 0x15,param_2 + 0x15);
  FUN_14004ff30(param_1 + 0x18,param_2 + 0x18);
  uVar4 = *(undefined4 *)((longlong)param_2 + 0xdc);
  uVar5 = *(undefined4 *)(param_2 + 0x1c);
  uVar6 = *(undefined4 *)((longlong)param_2 + 0xe4);
  *(undefined4 *)(param_1 + 0x1b) = *(undefined4 *)(param_2 + 0x1b);
  *(undefined4 *)((longlong)param_1 + 0xdc) = uVar4;
  *(undefined4 *)(param_1 + 0x1c) = uVar5;
  *(undefined4 *)((longlong)param_1 + 0xe4) = uVar6;
  *(undefined4 *)(param_1 + 0x1d) = *(undefined4 *)(param_2 + 0x1d);
  puVar9 = param_1 + 0x1e;
  *puVar9 = 0;
  param_1[0x1f] = 0;
  param_1[0x20] = 0;
  if ((longlong)(param_2[0x1f] - param_2[0x1e]) >> 4 != 0) {
    FUN_1400adcc0(puVar9);
    puVar9 = (undefined8 *)*puVar9;
    lVar2 = param_2[0x1f];
    if (param_2[0x1e] != lVar2) {
      lVar8 = param_2[0x1e] - (longlong)puVar9;
      do {
        *puVar9 = 0;
        puVar9[1] = 0;
        lVar3 = *(longlong *)(lVar8 + 8 + (longlong)puVar9);
        if (lVar3 != 0) {
          LOCK();
          piVar1 = (int *)(lVar3 + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        *puVar9 = *(undefined8 *)((longlong)puVar9 + lVar8);
        puVar9[1] = *(undefined8 *)(lVar8 + 8 + (longlong)puVar9);
        puVar9 = puVar9 + 2;
      } while ((longlong)puVar9 + lVar8 != lVar2);
    }
    FUN_140020260(puVar9,puVar9);
    param_1[0x1f] = puVar9;
  }
  uVar7 = param_2[0x22];
  param_1[0x21] = param_2[0x21];
  param_1[0x22] = uVar7;
  *(undefined4 *)(param_1 + 0x23) = *(undefined4 *)(param_2 + 0x23);
  *(undefined1 *)((longlong)param_1 + 0x11c) = *(undefined1 *)((longlong)param_2 + 0x11c);
  *(undefined4 *)(param_1 + 0x24) = *(undefined4 *)(param_2 + 0x24);
  param_1[0x25] = param_2[0x25];
  param_1[0x26] = param_2[0x26];
  *(undefined1 *)(param_1 + 0x27) = *(undefined1 *)(param_2 + 0x27);
  *(undefined4 *)((longlong)param_1 + 0x13c) = *(undefined4 *)((longlong)param_2 + 0x13c);
  param_1[0x28] = 0;
  param_1[0x29] = 0;
  if (param_2[0x29] != 0) {
    LOCK();
    piVar1 = (int *)(param_2[0x29] + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  param_1[0x28] = param_2[0x28];
  param_1[0x29] = param_2[0x29];
  *(undefined4 *)(param_1 + 0x2a) = *(undefined4 *)(param_2 + 0x2a);
  *(undefined4 *)((longlong)param_1 + 0x154) = *(undefined4 *)((longlong)param_2 + 0x154);
  *(undefined4 *)(param_1 + 0x2b) = *(undefined4 *)(param_2 + 0x2b);
  *(undefined4 *)((longlong)param_1 + 0x15c) = *(undefined4 *)((longlong)param_2 + 0x15c);
  *(undefined4 *)(param_1 + 0x2c) = *(undefined4 *)(param_2 + 0x2c);
  *(undefined8 *)((longlong)param_1 + 0x164) = *(undefined8 *)((longlong)param_2 + 0x164);
  uVar7 = param_2[0x2f];
  param_1[0x2e] = param_2[0x2e];
  param_1[0x2f] = uVar7;
  return param_1;
}


=== FUN_1400b6870 1400b6870

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 * FUN_1400b6870(longlong param_1,undefined8 *param_2,float param_3)

{
  undefined8 uVar1;
  int iVar2;
  double dVar3;
  double dVar4;
  int iVar5;
  LONG LVar6;
  ulonglong uVar7;
  int iVar8;
  longlong lVar9;
  longlong *plVar10;
  ulonglong uVar11;
  float fVar12;
  double dVar13;
  double dVar14;
  undefined4 uVar15;
  undefined4 uVar16;
  undefined1 auStack_288 [36];
  undefined4 uStack_264;
  undefined8 local_258;
  undefined8 uStack_250;
  undefined8 local_248;
  undefined8 uStack_240;
  undefined8 local_238;
  undefined8 uStack_230;
  undefined8 local_228;
  int local_220;
  tagRECT local_218;
  undefined1 local_208 [32];
  int local_1e8;
  int local_1e4;
  ulonglong local_88;
  
  local_88 = DAT_1403f19c0 ^ (ulonglong)auStack_288;
  if ((*(longlong *)(param_1 + 0xe8) != 0) && (*(longlong *)(param_1 + 0xf8) != 0)) {
    local_218.left = 0;
    local_218.top = 0;
    local_218.right = 0;
    local_218.bottom = 0;
    GetClientRect(*(HWND *)(param_1 + 0x40),&local_218);
    local_218.top = (LONG)((float)local_218.top * *(float *)(param_1 + 0x10c));
    local_218.bottom = (LONG)((float)local_218.bottom * *(float *)(param_1 + 0x10c));
    lVar9 = *(longlong *)(param_1 + 0xf0) + 0x108;
    if (lVar9 != 0) {
      local_218.right = (int)((float)local_218.right * *(float *)(param_1 + 0x108));
      local_218.left = (int)((float)local_218.left * *(float *)(param_1 + 0x108));
      FUN_1402d2e00(local_208,0,0x180);
      FUN_1400b65a0(local_208,*(undefined8 *)(param_1 + 0xf8));
      LVar6 = local_218.bottom;
      local_1e4 = local_218.bottom - local_218.top;
      local_1e8 = local_218.right - local_218.left;
      local_258 = 0;
      uStack_250 = 0;
      local_228 = 0;
      local_248 = 0;
      uStack_240 = 0;
      local_220 = 0;
      local_238 = 0;
      uStack_230 = 0;
      FUN_14001b080(lVar9,local_208,&local_258);
      iVar5 = local_228._4_4_;
      iVar8 = 0;
      uVar15 = (undefined4)DAT_140398708;
      uVar16 = (undefined4)((ulonglong)DAT_140398708 >> 0x20);
      lVar9 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x180);
      dVar14 = *(double *)(lVar9 + 0x140);
      dVar13 = (double)FUN_140048b30(lVar9,local_228._4_4_);
      plVar10 = *(longlong **)(lVar9 + 0x358);
      uVar7 = 0;
      uVar11 = *(longlong *)(lVar9 + 0x360) - (longlong)plVar10 >> 4;
      dVar4 = 0.0;
      do {
        if (uVar7 < uVar11) {
          dVar3 = dVar4 + ((double)(*(int *)(*plVar10 + 0x20) - iVar8) / DAT_140398750) /
                          (((double)CONCAT44(uVar16,uVar15) * DAT_140398650) / DAT_1403986f8);
          iVar2 = *(int *)(*plVar10 + 0x20);
        }
        else {
          dVar3 = dVar14 + (dVar13 - dVar14);
          iVar2 = iVar5;
        }
        if (iVar8 < iVar2) {
          uStack_264 = CONCAT31(uStack_264._1_3_,1);
          param_3 = param_3 / (float)(LVar6 - local_218.top);
          fVar12 = (float)(iVar8 - (int)local_228) / (float)local_220;
          dVar14 = (double)(((DAT_140398620 - param_3) - fVar12) /
                           ((float)(iVar2 - (int)local_228) / (float)local_220 - fVar12));
          dVar13 = DAT_140398678 - dVar14;
          *param_2 = CONCAT44(uStack_264,param_3);
          *(float *)(param_2 + 1) =
               (float)(dVar13 * (double)(float)dVar4 + (double)(float)dVar3 * dVar14);
          goto LAB_1400b6ad6;
        }
        if (uVar7 < uVar11) {
          iVar8 = *(int *)(*plVar10 + 0x20);
          uVar1 = *(undefined8 *)(*plVar10 + 0x28);
          uVar15 = (undefined4)uVar1;
          uVar16 = (undefined4)((ulonglong)uVar1 >> 0x20);
        }
        uVar7 = uVar7 + 1;
        plVar10 = plVar10 + 2;
        dVar4 = dVar3;
      } while (uVar7 <= uVar11);
      *param_2 = 0;
      *(undefined4 *)param_2 = 0;
      *(undefined4 *)(param_2 + 1) = 0;
LAB_1400b6ad6:
      FUN_1400b0fb0(local_208);
      return param_2;
    }
  }
  *param_2 = 0;
  *(undefined4 *)param_2 = 0;
  *(undefined4 *)(param_2 + 1) = 0;
  return param_2;
}


=== FUN_1400b6c00 1400b6c00

/* WARNING: Removing unreachable block (ram,0x0001400b6c7a) */
/* WARNING: Removing unreachable block (ram,0x0001400b6cd3) */

void FUN_1400b6c00(longlong param_1)

{
  int *piVar1;
  int iVar2;
  bool bVar3;
  bool bVar4;
  undefined8 *puVar5;
  longlong *plVar6;
  undefined8 uVar7;
  CD2DSolidColorBrush *pCVar8;
  undefined8 uVar9;
  longlong local_res18;
  longlong local_res20;
  undefined8 in_stack_ffffffffffffffa8;
  undefined4 uVar10;
  
  uVar10 = (undefined4)((ulonglong)in_stack_ffffffffffffffa8 >> 0x20);
  uVar9 = 0;
  bVar4 = false;
  bVar3 = false;
  puVar5 = (undefined8 *)FUN_1400f3188(0x20);
  if (puVar5 == (undefined8 *)0x0) {
    uVar7 = 0;
  }
  else {
    *puVar5 = 0;
    puVar5[1] = 0;
    puVar5[2] = 0;
    puVar5[3] = 0;
    plVar6 = (longlong *)FUN_140101490();
    if (plVar6 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
      FUN_140005e10(0x80004005);
    }
    local_res20 = (**(code **)(*plVar6 + 0x18))(plVar6);
    local_res20 = local_res20 + 0x18;
    FUN_140005a10(&local_res20,&DAT_14034796c,0);
    plVar6 = (longlong *)FUN_140101490();
    if (plVar6 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
      FUN_140005e10(0x80004005);
    }
    local_res18 = (**(code **)(*plVar6 + 0x18))(plVar6);
    local_res18 = local_res18 + 0x18;
    FUN_140005a10(&local_res18,L"MS Gothic",9);
    bVar4 = true;
    bVar3 = true;
    uVar7 = FUN_1401051dc(puVar5,*(undefined8 *)(param_1 + 0x158),&local_res18,DAT_140398770,
                          CONCAT44(uVar10,400),0,5,&local_res20,0,1);
  }
  *(undefined8 *)(param_1 + 0x110) = uVar7;
  if (bVar3) {
    LOCK();
    piVar1 = (int *)(local_res18 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_res18 + -0x18) + 8))();
    }
  }
  if (bVar4) {
    LOCK();
    piVar1 = (int *)(local_res20 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_res20 + -0x18) + 8))();
    }
  }
  pCVar8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
  if (pCVar8 == (CD2DSolidColorBrush *)0x0) {
    uVar7 = 0;
  }
  else {
    *(undefined8 *)pCVar8 = 0;
    *(undefined8 *)(pCVar8 + 8) = 0;
    *(undefined8 *)(pCVar8 + 0x10) = 0;
    *(undefined8 *)(pCVar8 + 0x18) = 0;
    *(undefined8 *)(pCVar8 + 0x20) = 0;
    *(undefined8 *)(pCVar8 + 0x28) = 0;
    *(undefined8 *)(pCVar8 + 0x30) = 0;
    *(undefined8 *)(pCVar8 + 0x38) = 0;
    uVar7 = CD2DSolidColorBrush::CD2DSolidColorBrush
                      (pCVar8,*(CRenderTarget **)(param_1 + 0x158),0xcccccc,0xff,
                       (CD2DBrushProperties *)0x0,1);
  }
  *(undefined8 *)(param_1 + 0x118) = uVar7;
  pCVar8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
  if (pCVar8 == (CD2DSolidColorBrush *)0x0) {
    uVar7 = 0;
  }
  else {
    *(undefined8 *)pCVar8 = 0;
    *(undefined8 *)(pCVar8 + 8) = 0;
    *(undefined8 *)(pCVar8 + 0x10) = 0;
    *(undefined8 *)(pCVar8 + 0x18) = 0;
    *(undefined8 *)(pCVar8 + 0x20) = 0;
    *(undefined8 *)(pCVar8 + 0x28) = 0;
    *(undefined8 *)(pCVar8 + 0x30) = 0;
    *(undefined8 *)(pCVar8 + 0x38) = 0;
    uVar7 = CD2DSolidColorBrush::CD2DSolidColorBrush
                      (pCVar8,*(CRenderTarget **)(param_1 + 0x158),0x555555,0xff,
                       (CD2DBrushProperties *)0x0,1);
  }
  *(undefined8 *)(param_1 + 0x128) = uVar7;
  pCVar8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
  if (pCVar8 == (CD2DSolidColorBrush *)0x0) {
    uVar7 = 0;
  }
  else {
    *(undefined8 *)pCVar8 = 0;
    *(undefined8 *)(pCVar8 + 8) = 0;
    *(undefined8 *)(pCVar8 + 0x10) = 0;
    *(undefined8 *)(pCVar8 + 0x18) = 0;
    *(undefined8 *)(pCVar8 + 0x20) = 0;
    *(undefined8 *)(pCVar8 + 0x28) = 0;
    *(undefined8 *)(pCVar8 + 0x30) = 0;
    *(undefined8 *)(pCVar8 + 0x38) = 0;
    uVar7 = CD2DSolidColorBrush::CD2DSolidColorBrush
                      (pCVar8,*(CRenderTarget **)(param_1 + 0x158),0x222222,0xff,
                       (CD2DBrushProperties *)0x0,1);
  }
  *(undefined8 *)(param_1 + 0x130) = uVar7;
  pCVar8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
  if (pCVar8 == (CD2DSolidColorBrush *)0x0) {
    uVar7 = 0;
  }
  else {
    *(undefined8 *)pCVar8 = 0;
    *(undefined8 *)(pCVar8 + 8) = 0;
    *(undefined8 *)(pCVar8 + 0x10) = 0;
    *(undefined8 *)(pCVar8 + 0x18) = 0;
    *(undefined8 *)(pCVar8 + 0x20) = 0;
    *(undefined8 *)(pCVar8 + 0x28) = 0;
    *(undefined8 *)(pCVar8 + 0x30) = 0;
    *(undefined8 *)(pCVar8 + 0x38) = 0;
    uVar7 = CD2DSolidColorBrush::CD2DSolidColorBrush
                      (pCVar8,*(CRenderTarget **)(param_1 + 0x158),0x999999,0xff,
                       (CD2DBrushProperties *)0x0,1);
  }
  *(undefined8 *)(param_1 + 0x120) = uVar7;
  pCVar8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
  if (pCVar8 == (CD2DSolidColorBrush *)0x0) {
    uVar7 = 0;
  }
  else {
    *(undefined8 *)pCVar8 = 0;
    *(undefined8 *)(pCVar8 + 8) = 0;
    *(undefined8 *)(pCVar8 + 0x10) = 0;
    *(undefined8 *)(pCVar8 + 0x18) = 0;
    *(undefined8 *)(pCVar8 + 0x20) = 0;
    *(undefined8 *)(pCVar8 + 0x28) = 0;
    *(undefined8 *)(pCVar8 + 0x30) = 0;
    *(undefined8 *)(pCVar8 + 0x38) = 0;
    uVar7 = CD2DSolidColorBrush::CD2DSolidColorBrush
                      (pCVar8,*(CRenderTarget **)(param_1 + 0x158),0xff,0xff,
                       (CD2DBrushProperties *)0x0,1);
  }
  *(undefined8 *)(param_1 + 0x138) = uVar7;
  pCVar8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
  if (pCVar8 == (CD2DSolidColorBrush *)0x0) {
    uVar7 = 0;
  }
  else {
    *(undefined8 *)pCVar8 = 0;
    *(undefined8 *)(pCVar8 + 8) = 0;
    *(undefined8 *)(pCVar8 + 0x10) = 0;
    *(undefined8 *)(pCVar8 + 0x18) = 0;
    *(undefined8 *)(pCVar8 + 0x20) = 0;
    *(undefined8 *)(pCVar8 + 0x28) = 0;
    *(undefined8 *)(pCVar8 + 0x30) = 0;
    *(undefined8 *)(pCVar8 + 0x38) = 0;
    uVar7 = CD2DSolidColorBrush::CD2DSolidColorBrush
                      (pCVar8,*(CRenderTarget **)(param_1 + 0x158),0xe65c07,0xff,
                       (CD2DBrushProperties *)0x0,1);
  }
  *(undefined8 *)(param_1 + 0x140) = uVar7;
  pCVar8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
  if (pCVar8 == (CD2DSolidColorBrush *)0x0) {
    uVar7 = 0;
  }
  else {
    *(undefined8 *)pCVar8 = 0;
    *(undefined8 *)(pCVar8 + 8) = 0;
    *(undefined8 *)(pCVar8 + 0x10) = 0;
    *(undefined8 *)(pCVar8 + 0x18) = 0;
    *(undefined8 *)(pCVar8 + 0x20) = 0;
    *(undefined8 *)(pCVar8 + 0x28) = 0;
    *(undefined8 *)(pCVar8 + 0x30) = 0;
    *(undefined8 *)(pCVar8 + 0x38) = 0;
    uVar7 = CD2DSolidColorBrush::CD2DSolidColorBrush
                      (pCVar8,*(CRenderTarget **)(param_1 + 0x158),0xedaa6f,0xff,
                       (CD2DBrushProperties *)0x0,1);
  }
  *(undefined8 *)(param_1 + 0x148) = uVar7;
  pCVar8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
  if (pCVar8 != (CD2DSolidColorBrush *)0x0) {
    *(undefined8 *)pCVar8 = 0;
    *(undefined8 *)(pCVar8 + 8) = 0;
    *(undefined8 *)(pCVar8 + 0x10) = 0;
    *(undefined8 *)(pCVar8 + 0x18) = 0;
    *(undefined8 *)(pCVar8 + 0x20) = 0;
    *(undefined8 *)(pCVar8 + 0x28) = 0;
    *(undefined8 *)(pCVar8 + 0x30) = 0;
    *(undefined8 *)(pCVar8 + 0x38) = 0;
    uVar9 = CD2DSolidColorBrush::CD2DSolidColorBrush
                      (pCVar8,*(CRenderTarget **)(param_1 + 0x158),0xffdec9,0xff,
                       (CD2DBrushProperties *)0x0,1);
  }
  *(undefined8 *)(param_1 + 0x150) = uVar9;
  return;
}


=== FUN_1400b70b0 1400b70b0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400b70b0(longlong param_1)

{
  undefined8 uVar1;
  undefined1 auStack_88 [32];
  undefined4 local_68;
  undefined4 local_64;
  HWND local_60;
  undefined8 local_58;
  tagRECT local_50;
  wchar_t *local_38;
  float local_18;
  float local_14;
  ulonglong local_10;
  
  local_10 = DAT_1403f19c0 ^ (ulonglong)auStack_88;
  uVar1 = FUN_1400f5620();
  if ((int)uVar1 != -1) {
    FUN_1400f5994(param_1,1,0);
    uVar1 = FUN_1400f605c(param_1);
    FUN_140106a1c(uVar1,&local_18);
    local_14 = DAT_1403987c8 / local_14;
    *(float *)(param_1 + 0x108) = DAT_1403987c8 / local_18;
    *(float *)(param_1 + 0x10c) = local_14;
    uVar1 = FUN_1400f605c(param_1);
    *(undefined8 *)(param_1 + 0x158) = uVar1;
    FUN_140106e58(uVar1,1);
    FUN_1400b6c00(param_1);
    (**(code **)(*(longlong *)(param_1 + 0x1a0) + 0x2c8))
              ((longlong *)(param_1 + 0x1a0),param_1,0x80000001);
    local_60 = *(HWND *)(param_1 + 0x40);
    local_38 = L"hoge";
    local_68 = 0x48;
    local_64 = 0x110;
    local_58 = 1;
    GetClientRect(local_60,&local_50);
    SendMessageW(*(HWND *)(param_1 + 0x1e0),0x432,0,(LPARAM)&local_68);
    SendMessageW(*(HWND *)(param_1 + 0x1e0),0x403,3,0);
    SendMessageW(*(HWND *)(param_1 + 0x1e0),0x403,1,0);
    SendMessageW(*(HWND *)(param_1 + 0x1e0),0x418,0,0x96);
    uVar1 = 0;
  }
  return uVar1;
}


=== FUN_1400b7220 1400b7220

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 FUN_1400b7220(longlong param_1)

{
  BOOL BVar1;
  undefined1 auStack_58 [32];
  undefined8 local_38;
  undefined8 uStack_30;
  tagRECT local_28;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_58;
  BVar1 = IsWindowVisible(*(HWND *)(param_1 + 0x40));
  if (BVar1 != 0) {
    local_28.left = 0;
    local_28.top = 0;
    local_28.right = 0;
    local_28.bottom = 0;
    GetClientRect(*(HWND *)(param_1 + 0x40),&local_28);
    local_28.top = (int)((float)local_28.top * *(float *)(param_1 + 0x10c));
    local_28.left = (int)((float)local_28.left * *(float *)(param_1 + 0x108));
    local_38 = _DAT_140398920;
    uStack_30 = _UNK_140398928;
    local_28.bottom = (int)((float)local_28.bottom * *(float *)(param_1 + 0x10c));
    local_28.right = (int)((float)local_28.right * *(float *)(param_1 + 0x108));
    FUN_140105b60(*(undefined8 *)(param_1 + 0x158),&local_38);
    FUN_1400b4bb0(param_1,&local_28);
  }
  return 1;
}


=== FUN_1400b7310 1400b7310

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400b7310(longlong param_1)

{
  undefined1 auStack_88 [32];
  undefined4 local_68 [2];
  undefined8 local_60;
  undefined8 local_58;
  tagRECT local_50 [3];
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_88;
  local_68[0] = 0x48;
  if (param_1 == 0) {
    local_60 = 0;
  }
  else {
    local_60 = *(undefined8 *)(param_1 + 0x40);
  }
  local_58 = 1;
  GetClientRect(*(HWND *)(param_1 + 0x40),local_50);
  SendMessageW(*(HWND *)(param_1 + 0x1e0),0x434,0,(LPARAM)local_68);
  return;
}


=== FUN_1400b7390 1400b7390

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400b7390(longlong *param_1,ulonglong param_2)

{
  int *piVar1;
  float fVar2;
  char cVar3;
  SHORT SVar4;
  int iVar5;
  longlong *plVar6;
  HCURSOR hCursor;
  undefined8 *puVar7;
  undefined8 uVar8;
  undefined8 ****ppppuVar9;
  longlong lVar10;
  uint uVar11;
  ulonglong uVar12;
  longlong lVar13;
  undefined4 uVar14;
  undefined1 auStack_1c8 [32];
  undefined8 ****local_1a8;
  undefined8 uStack_1a0;
  undefined8 local_198;
  ulonglong local_190;
  uint local_188;
  undefined4 uStack_184;
  tagPOINT local_178;
  tagTRACKMOUSEEVENT local_170;
  tagPOINT local_158 [2];
  undefined1 local_148 [16];
  undefined1 local_138 [32];
  longlong *local_118;
  longlong *local_110;
  longlong *local_f8;
  ulonglong *local_f0;
  int *local_e0;
  ulonglong local_c8;
  ulonglong local_c0;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_1c8;
  uVar11 = 0;
  local_188 = 0;
  if (param_1[0x1d] == 0) {
    return;
  }
  if (param_1[0x1f] == 0) {
    return;
  }
  GetCursorPos(local_158);
  local_178.y = local_158[0].y;
  ScreenToClient((HWND)param_1[8],&local_178);
  if ((((*(char *)((longlong)param_1 + 0x184) != '\0') && ((int)param_1[0x30] == (int)param_2)) &&
      ((int)param_1[0x2f] == local_158[0].x)) &&
     (*(int *)((longlong)param_1 + 0x17c) == local_158[0].y)) {
    return;
  }
  if (*(char *)(param_1[0x1f] + 0x30) != '\0') {
    FUN_140166984(param_1 + 0x34,&DAT_14034796c,param_1,1);
    *(undefined1 *)((longlong)param_1 + 0x164) = 0;
    return;
  }
  cVar3 = *(char *)((longlong)param_1 + 0x164);
  plVar6 = (longlong *)
           FUN_1400b6870(param_1,&local_188,
                         (float)local_178.y * *(float *)((longlong)param_1 + 0x10c));
  param_1[0x2c] = *plVar6;
  *(int *)(param_1 + 0x2d) = (int)plVar6[1];
  if ((cVar3 == '\0') && (*(char *)((longlong)param_1 + 0x164) != '\0')) {
    SetTimer((HWND)param_1[8],param_1[0x69],100,(TIMERPROC)0x0);
  }
  local_170.hwndTrack = (HWND)param_1[8];
  local_170.cbSize = 0x18;
  local_170.dwFlags = 2;
  TrackMouseEvent(&local_170);
  if (*(char *)((longlong)param_1 + 0x189) == '\0') goto LAB_1400b754f;
  if ((char)param_1[0x31] != '\0') {
    SVar4 = GetKeyState(0x1b);
    if (SVar4 < 0) {
      if (((char)param_1[0x31] != '\0') &&
         (*(undefined2 *)(param_1 + 0x31) = 0, *(int *)((longlong)param_1 + 0x18c) == 1)) {
        *(double *)(*(longlong *)(param_1[0x1d] + 0x180) + 0x140) =
             (double)*(float *)(param_1 + 0x32);
      }
      goto LAB_1400b754f;
    }
    if ((char)param_1[0x31] != '\0') goto LAB_1400b754f;
  }
  *(undefined1 *)(param_1 + 0x31) = 1;
LAB_1400b754f:
  hCursor = LoadCursorW((HINSTANCE)0x0,(LPCWSTR)0x7f00);
  FUN_1402d2e00(local_148,0,0xf8);
  FUN_140046310(local_148);
  if (((char)param_1[0x31] != '\0') && (*(int *)((longlong)param_1 + 0x18c) == 1)) {
    *(double *)(*(longlong *)(param_1[0x1d] + 0x180) + 0x140) =
         (double)((*(float *)(param_1 + 0x2d) - *(float *)((longlong)param_1 + 0x174)) +
                 *(float *)(param_1 + 0x32));
  }
  if ((((param_2 >> 2 & 1) != 0) && ((param_2 >> 3 & 1) == 0)) ||
     (((char)param_1[0x31] != '\0' && (*(int *)((longlong)param_1 + 0x18c) == 1)))) {
    uVar14 = (undefined4)*(undefined8 *)(*(longlong *)(param_1[0x1d] + 0x180) + 0x140);
    iVar5 = FUN_140008b20(&DAT_14034851c,uVar14);
    FUN_140003e70(&local_1a8,(longlong)iVar5,0);
    ppppuVar9 = &local_1a8;
    if (7 < local_190) {
      ppppuVar9 = local_1a8;
    }
    FUN_140008b80(ppppuVar9,(longlong)iVar5 + 1,&DAT_14034851c,uVar14);
    ppppuVar9 = &local_1a8;
    if (7 < local_190) {
      ppppuVar9 = local_1a8;
    }
    puVar7 = (undefined8 *)FUN_1400c0c00(&DAT_140406500,&local_188,0x212,ppppuVar9);
    uVar8 = FUN_140058700(local_138,*puVar7);
    FUN_140058700(uVar8,&DAT_1403484c8);
    LOCK();
    piVar1 = (int *)(CONCAT44(uStack_184,local_188) + -8);
    iVar5 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar5 < 2) {
      (**(code **)(**(longlong **)(CONCAT44(uStack_184,local_188) + -0x18) + 8))();
    }
    FUN_140002a40(&local_1a8);
    uVar14 = (undefined4)*(undefined8 *)(*(longlong *)(param_1[0x1d] + 0x180) + 0x140);
    iVar5 = FUN_140008b20(&DAT_14034851c,uVar14);
    FUN_140003e70(&local_1a8,(longlong)iVar5,0);
    uVar11 = 0x30;
    ppppuVar9 = &local_1a8;
    if (7 < local_190) {
      ppppuVar9 = local_1a8;
    }
    FUN_140008b80(ppppuVar9,(longlong)iVar5 + 1,&DAT_14034851c,uVar14);
    ppppuVar9 = &local_1a8;
    if (7 < local_190) {
      ppppuVar9 = local_1a8;
    }
    puVar7 = (undefined8 *)FUN_1400c0c00(&DAT_140406500,&local_188,0x211,ppppuVar9);
    uVar8 = FUN_140058700(local_138,*puVar7);
    FUN_140058700(uVar8,&DAT_1403484c8);
    LOCK();
    piVar1 = (int *)(CONCAT44(uStack_184,local_188) + -8);
    iVar5 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar5 < 2) {
      (**(code **)(**(longlong **)(CONCAT44(uStack_184,local_188) + -0x18) + 8))();
    }
    FUN_140002a40(&local_1a8);
    hCursor = LoadCursorW((HINSTANCE)0x0,(LPCWSTR)0x7f85);
  }
  (**(code **)(*param_1 + 0x2d0))(param_1);
  fVar2 = *(float *)(param_1 + 0x2d);
  iVar5 = FUN_140008b20(&DAT_14034851c,SUB84((double)fVar2,0));
  FUN_140003e70(&local_1a8,(longlong)iVar5,0);
  ppppuVar9 = &local_1a8;
  if (7 < local_190) {
    ppppuVar9 = local_1a8;
  }
  FUN_140008b80(ppppuVar9,(longlong)iVar5 + 1,&DAT_14034851c,SUB84((double)fVar2,0));
  ppppuVar9 = &local_1a8;
  if (7 < local_190) {
    ppppuVar9 = local_1a8;
  }
  puVar7 = (undefined8 *)FUN_1400c0c00(&DAT_140406500,&local_188,0x210,ppppuVar9);
  FUN_140058700(local_138,*puVar7);
  LOCK();
  piVar1 = (int *)(CONCAT44(uStack_184,local_188) + -8);
  iVar5 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar5 < 2) {
    (**(code **)(**(longlong **)(CONCAT44(uStack_184,local_188) + -0x18) + 8))();
  }
  FUN_140002a40(&local_1a8);
  uStack_1a0 = 0;
  local_198 = 0;
  local_190 = 7;
  local_1a8 = (undefined8 ****)0x0;
  local_188 = uVar11 | 0xe;
  local_170.cbSize = 0;
  local_170.dwFlags = 0;
  local_170.hwndTrack = (HWND)0x0;
  if ((((byte)local_c0 & 0x22) == 2) || (uVar12 = *local_f0, uVar12 == 0)) {
    if (((local_c0 & 4) == 0) && (*local_f8 != 0)) {
      lVar10 = *local_118;
      lVar13 = ((longlong)*local_e0 * 2 - lVar10) + *local_f8 >> 1;
    }
    else {
      lVar13 = 0;
      lVar10 = 0;
    }
  }
  else {
    lVar10 = *local_110;
    if (uVar12 < local_c8) {
      uVar12 = local_c8;
    }
    lVar13 = (longlong)(uVar12 - lVar10) >> 1;
  }
  if (lVar10 != 0) {
    FUN_14000cf80(&local_1a8,lVar10,lVar13);
  }
  ppppuVar9 = &local_1a8;
  if (7 < local_190) {
    ppppuVar9 = local_1a8;
  }
  FUN_140166984(param_1 + 0x34,ppppuVar9,param_1,1);
  FUN_140002a40(&local_1a8);
  SetCursor(hCursor);
  param_1[0x2f] = CONCAT44(local_158[0].y,local_158[0].x);
  *(int *)(param_1 + 0x30) = (int)param_2;
  *(undefined1 *)((longlong)param_1 + 0x184) = 1;
  FUN_140043bf0(local_148);
  return;
}


=== FUN_1400b7a00 1400b7a00

void FUN_1400b7a00(longlong *param_1)

{
  if (*(char *)((longlong)param_1 + 0x164) != '\0') {
    *(undefined1 *)((longlong)param_1 + 0x164) = 0;
    KillTimer((HWND)param_1[8],param_1[0x69]);
    (**(code **)(*param_1 + 0x2d0))(param_1);
  }
  FUN_1400f5620(param_1);
  return;
}


=== FUN_1400b7a80 1400b7a80

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400b7a80(longlong param_1,ulonglong param_2)

{
  undefined4 uVar1;
  undefined8 *puVar2;
  HWND pHVar3;
  undefined1 auStack_48 [32];
  undefined1 local_28 [16];
  tagPOINT local_18;
  ulonglong local_10;
  
  local_10 = DAT_1403f19c0 ^ (ulonglong)auStack_48;
  if (((*(longlong *)(param_1 + 0xe8) != 0) && (*(longlong *)(param_1 + 0xf8) != 0)) &&
     (*(char *)(*(longlong *)(param_1 + 0xf8) + 0x30) == '\0')) {
    GetCursorPos(&local_18);
    ScreenToClient(*(HWND *)(param_1 + 0x40),&local_18);
    *(ulonglong *)(param_1 + 0x194) = CONCAT44(local_18.y,local_18.x);
    *(float *)(param_1 + 400) =
         (float)*(double *)(*(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x180) + 0x140);
    puVar2 = (undefined8 *)
             FUN_1400b6870(param_1,local_28,(float)local_18.y * *(float *)(param_1 + 0x10c));
    *(undefined8 *)(param_1 + 0x160) = *puVar2;
    uVar1 = *(undefined4 *)(puVar2 + 1);
    *(undefined4 *)(param_1 + 0x168) = uVar1;
    *(undefined8 *)(param_1 + 0x16c) = *(undefined8 *)(param_1 + 0x160);
    *(undefined4 *)(param_1 + 0x174) = uVar1;
    *(undefined4 *)(param_1 + 0x18c) = 0;
    *(undefined2 *)(param_1 + 0x188) = 0x100;
    if (((param_2 >> 2 & 1) != 0) && (((uint)param_2 >> 3 & 1) == 0)) {
      *(undefined4 *)(param_1 + 0x18c) = 1;
    }
    pHVar3 = SetCapture(*(HWND *)(param_1 + 0x40));
    CWnd::FromHandle(pHVar3);
  }
  return;
}


=== FUN_1400b7bb0 1400b7bb0

void FUN_1400b7bb0(longlong param_1)

{
  if ((*(char *)(param_1 + 0x188) != '\0') && (*(int *)(param_1 + 0x18c) == 1)) {
    (**(code **)(**(longlong **)(param_1 + 0xe8) + 200))(*(longlong **)(param_1 + 0xe8),1);
  }
  *(undefined2 *)(param_1 + 0x188) = 0;
                    /* WARNING: Could not recover jumptable at 0x0001400b7bee. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  ReleaseCapture();
  return;
}


=== FUN_1400b7c00 1400b7c00

void FUN_1400b7c00(longlong param_1,longlong param_2)

{
  SHORT SVar1;
  ushort uVar2;
  ushort uVar3;
  
  if (param_2 != *(longlong *)(param_1 + 0x348)) {
    FUN_1400f5620();
    return;
  }
  SVar1 = GetKeyState(0x11);
  uVar2 = SVar1 >> 0x1f & 8;
  SVar1 = GetKeyState(0x10);
  uVar3 = uVar2 | 4;
  if (-1 < SVar1) {
    uVar3 = uVar2;
  }
  SVar1 = GetKeyState(0x12);
  uVar2 = uVar3 | 0x20;
  if (-1 < SVar1) {
    uVar2 = uVar3;
  }
  SVar1 = GetKeyState(0x1b);
  uVar3 = uVar2 | 0x80;
  if (-1 < SVar1) {
    uVar3 = uVar2;
  }
  FUN_1400b7390(param_1,uVar3,0);
  return;
}


=== FUN_1400b7ca0 1400b7ca0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400b7ca0(undefined8 *param_1,undefined8 *param_2,longlong param_3,float *param_4,
                  float param_5)

{
  float fVar1;
  float fVar2;
  undefined4 uVar3;
  int iVar4;
  float fVar5;
  float fVar6;
  undefined1 auStack_e8 [32];
  float local_c8;
  undefined4 local_c0;
  undefined4 local_b8;
  undefined8 local_a8;
  undefined8 local_a0;
  ulonglong local_98;
  
  local_98 = DAT_1403f19c0 ^ (ulonglong)auStack_e8;
  local_a0 = 0;
  local_a8 = 0;
  iVar4 = GdipCreatePath(0,&local_a8);
  uVar3 = DAT_1403987c4;
  fVar1 = *param_4;
  fVar6 = param_4[1];
  fVar5 = param_4[2];
  fVar2 = param_4[3];
  local_b8 = DAT_1403987c4;
  local_c0 = DAT_1403987d8;
  local_c8 = param_5;
  local_a0._0_4_ = iVar4;
  iVar4 = GdipAddPathArc(local_a8,fVar1,fVar6,param_5);
  fVar5 = (fVar1 + fVar5) - param_5;
  local_b8 = uVar3;
  if (iVar4 != 0) {
    local_a0._0_4_ = iVar4;
  }
  local_c0 = DAT_1403987e8;
  local_c8 = param_5;
  iVar4 = GdipAddPathArc(local_a8,fVar5,fVar6,param_5);
  fVar6 = (fVar6 + fVar2) - param_5;
  local_b8 = uVar3;
  if (iVar4 != 0) {
    local_a0._0_4_ = iVar4;
  }
  local_c0 = DAT_1403987f0;
  local_c8 = param_5;
  iVar4 = GdipAddPathArc(local_a8,fVar5,fVar6,param_5);
  local_b8 = uVar3;
  if (iVar4 != 0) {
    local_a0._0_4_ = iVar4;
  }
  local_c0 = DAT_1403987f4;
  local_c8 = param_5;
  iVar4 = GdipAddPathArc(local_a8,fVar1,fVar6,param_5);
  if (iVar4 != 0) {
    local_a0._0_4_ = iVar4;
  }
  iVar4 = GdipClosePathFigures(local_a8);
  if (iVar4 != 0) {
    local_a0._0_4_ = iVar4;
  }
  if (param_3 != 0) {
    iVar4 = GdipFillPath(*param_1,*(undefined8 *)(param_3 + 8),local_a8);
    if (iVar4 != 0) {
      *(int *)(param_1 + 1) = iVar4;
    }
  }
  if (param_2 != (undefined8 *)0x0) {
    iVar4 = GdipDrawPath(*param_1,*param_2,local_a8);
    if (iVar4 != 0) {
      *(int *)(param_1 + 1) = iVar4;
    }
  }
  GdipDeletePath(local_a8);
  return;
}


=== FUN_1400b7ee0 1400b7ee0

undefined ** FUN_1400b7ee0(void)

{
  return &PTR_s_CSlidePreviewWnd_140392640;
}


=== FUN_1400b7ef0 1400b7ef0

undefined8 FUN_1400b7ef0(void)

{
  return 0x1403925d0;
}


=== FUN_1400b7f00 1400b7f00

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

CWnd * FUN_1400b7f00(CWnd *param_1)

{
  HINSTANCE hInstance;
  BOOL BVar1;
  int iVar2;
  longlong lVar3;
  HBRUSH pHVar4;
  HPEN pHVar5;
  undefined1 auStack_98 [32];
  CWnd *local_78;
  tagWNDCLASSW local_68;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_98;
  local_78 = param_1;
  CWnd::CWnd(param_1);
  *(undefined ***)param_1 = CSlidePreviewWnd::vftable;
  *(wchar_t **)(param_1 + 0xe8) = L"MargreteSlidePreviewWnd";
  *(undefined8 *)(param_1 + 0xf0) = 0;
  *(undefined8 *)(param_1 + 0xf8) = 0;
  *(undefined8 *)(param_1 + 0x100) = 0;
  *(undefined8 *)(param_1 + 0x110) = 0;
  *(undefined ***)(param_1 + 0x108) = CBrush::vftable;
  *(undefined8 *)(param_1 + 0x120) = 0;
  *(undefined ***)(param_1 + 0x118) = CPen::vftable;
  *(undefined8 *)(param_1 + 0x130) = 0;
  *(undefined ***)(param_1 + 0x128) = CPen::vftable;
  *(undefined8 *)(param_1 + 0x140) = 0;
  *(undefined ***)(param_1 + 0x138) = CPen::vftable;
  *(undefined8 *)(param_1 + 0x150) = 0;
  *(undefined ***)(param_1 + 0x148) = CPen::vftable;
  *(undefined8 *)(param_1 + 0x160) = 0;
  *(undefined ***)(param_1 + 0x158) = CBrush::vftable;
  *(undefined8 *)(param_1 + 0x170) = 0;
  *(undefined ***)(param_1 + 0x168) = CBrush::vftable;
  *(undefined8 *)(param_1 + 0x180) = 0;
  *(undefined ***)(param_1 + 0x178) = CBrush::vftable;
  *(undefined8 *)(param_1 + 400) = 0;
  *(undefined ***)(param_1 + 0x188) = CBrush::vftable;
  lVar3 = FUN_1401297ac();
  hInstance = *(HINSTANCE *)(lVar3 + 0x10);
  BVar1 = GetClassInfoW(hInstance,*(LPCWSTR *)(param_1 + 0xe8),&local_68);
  if (BVar1 == 0) {
    local_68.style = 0xb;
    local_68.lpfnWndProc = (WNDPROC)FUN_1400f3c24();
    local_68.cbClsExtra = 0;
    local_68.cbWndExtra = 0;
    local_68.hIcon = (HICON)0x0;
    local_68.hInstance = hInstance;
    FUN_1401297ac();
    local_68.hCursor = LoadCursorW((HINSTANCE)0x0,(LPCWSTR)0x7f00);
    local_68.hbrBackground = (HBRUSH)0x0;
    local_68.lpszMenuName = (LPCWSTR)0x0;
    local_68.lpszClassName = *(LPCWSTR *)(param_1 + 0xe8);
    iVar2 = FUN_1400f3e4c(&local_68);
    if (iVar2 == 0) {
                    /* WARNING: Subroutine does not return */
      FUN_1400fcdf8();
    }
  }
  pHVar4 = CreateSolidBrush(0);
  Attach(param_1 + 0x108,pHVar4);
  pHVar5 = CreatePen(0,1,0xcccccc);
  Attach(param_1 + 0x118,pHVar5);
  pHVar5 = CreatePen(0,1,0x555555);
  Attach(param_1 + 0x128,pHVar5);
  pHVar5 = CreatePen(0,1,0x222222);
  Attach(param_1 + 0x138,pHVar5);
  pHVar5 = CreatePen(0,1,0xff);
  Attach(param_1 + 0x148,pHVar5);
  pHVar4 = CreateSolidBrush(0xee3300);
  Attach(param_1 + 0x158,pHVar4);
  pHVar4 = CreateSolidBrush(0xffee00);
  Attach(param_1 + 0x168,pHVar4);
  pHVar4 = CreateSolidBrush(0xacac00);
  Attach(param_1 + 0x178,pHVar4);
  pHVar4 = CreateSolidBrush(0xeeeeee);
  Attach(param_1 + 0x188,pHVar4);
  return param_1;
}


