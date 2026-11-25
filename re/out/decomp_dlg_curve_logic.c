=== FUN_14003b250 14003b250

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 FUN_14003b250(longlong param_1,undefined8 param_2)

{
  longlong lVar1;
  ulonglong uVar2;
  ulonglong uVar3;
  undefined1 auStack_78 [32];
  ulonglong local_58;
  ulonglong uStack_50;
  longlong local_48;
  longlong local_30;
  ulonglong *puStack_28;
  ulonglong *local_20;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_78;
  uVar3 = 0;
  local_30 = 0;
  puStack_28 = (ulonglong *)0x0;
  local_20 = (ulonglong *)0x0;
  local_58 = 0;
  uStack_50 = 0;
  FUN_14003cb70(&local_30,0,&local_58);
  uStack_50 = *(ulonglong *)(param_1 + 0x1c0);
  local_58 = *(ulonglong *)(param_1 + 0x1b8);
  if (puStack_28 == local_20) {
    FUN_14003cb70(&local_30,puStack_28,&local_58);
  }
  else {
    *puStack_28 = local_58;
    puStack_28[1] = uStack_50;
    puStack_28 = puStack_28 + 2;
  }
  uStack_50 = *(ulonglong *)(param_1 + 0x1d0);
  local_58 = *(ulonglong *)(param_1 + 0x1c8);
  if (puStack_28 == local_20) {
    FUN_14003cb70(&local_30,(int)local_58,&local_58);
  }
  else {
    *puStack_28 = local_58;
    puStack_28[1] = uStack_50;
    puStack_28 = puStack_28 + 2;
  }
  local_58 = _DAT_140398950;
  uStack_50 = _UNK_140398958;
  if (puStack_28 == local_20) {
    FUN_14003cb70(&local_30,puStack_28,&local_58);
  }
  else {
    *puStack_28 = 0x3ff0000000000000;
    puStack_28[1] = 0x3ff0000000000000;
    puStack_28 = puStack_28 + 2;
  }
  local_58 = 0;
  uStack_50 = 0;
  local_48 = 0;
  uVar2 = (longlong)puStack_28 - local_30 >> 4;
  if (uVar2 != 0) {
    if (0xfffffffffffffff < uVar2) {
                    /* WARNING: Subroutine does not return */
      FUN_1400092c0();
    }
    uVar2 = uVar2 * 0x10;
    if (uVar2 != 0) {
      if (uVar2 < 0x1000) {
        uVar3 = FUN_1400f3188(uVar2);
      }
      else {
        if (uVar2 + 0x27 <= uVar2) {
                    /* WARNING: Subroutine does not return */
          FUN_140002740();
        }
        lVar1 = FUN_1400f3188();
        if (lVar1 == 0) {
                    /* WARNING: Subroutine does not return */
          FUN_1402a2d34();
        }
        uVar3 = lVar1 + 0x27U & 0xffffffffffffffe0;
        *(longlong *)(uVar3 - 8) = lVar1;
      }
    }
    local_48 = uVar3 + uVar2;
    uVar2 = (longlong)puStack_28 - local_30;
    local_58 = uVar3;
    uStack_50 = uVar3;
    FUN_1402d2760(uVar3,local_30,uVar2);
    uStack_50 = (uVar2 & 0xfffffffffffffff0) + uVar3;
  }
  FUN_140008f00(param_2,&local_58);
  if (local_30 != 0) {
    uVar3 = (longlong)local_20 - local_30 & 0xfffffffffffffff0;
    if (0xfff < uVar3) {
      if (0x1f < (local_30 - *(longlong *)(local_30 + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(*(longlong *)(local_30 + -8),uVar3 + 0x27);
      }
    }
    FUN_140004c40();
  }
  return param_2;
}


=== FUN_140008fe0 140008fe0

undefined8 * FUN_140008fe0(longlong *param_1,undefined8 *param_2,double param_3)

{
  longlong *plVar1;
  undefined8 uVar2;
  double dVar3;
  undefined8 *puVar4;
  longlong lVar5;
  int iVar6;
  
  plVar1 = param_1 + 5;
  if (plVar1 != param_1) {
    FUN_140009170(plVar1);
  }
  dVar3 = DAT_140398678;
  lVar5 = param_1[6];
  puVar4 = (undefined8 *)*plVar1;
  if (1 < (ulonglong)(lVar5 - (longlong)puVar4 >> 4)) {
    do {
      iVar6 = 0;
      if (lVar5 - (longlong)puVar4 >> 4 != 1) {
        lVar5 = 0;
        do {
          iVar6 = iVar6 + 1;
          *(double *)(lVar5 + (longlong)puVar4) =
               param_3 * *(double *)(lVar5 + 0x10 + (longlong)puVar4) +
               (dVar3 - param_3) * *(double *)(lVar5 + (longlong)puVar4);
          *(double *)(lVar5 + 8 + (longlong)puVar4) =
               param_3 * *(double *)(lVar5 + 0x18 + (longlong)puVar4) +
               (dVar3 - param_3) * *(double *)(lVar5 + 8 + (longlong)puVar4);
          lVar5 = lVar5 + 0x10;
          puVar4 = (undefined8 *)*plVar1;
        } while ((ulonglong)(longlong)iVar6 < (param_1[6] - (longlong)puVar4 >> 4) - 1U);
      }
      param_1[6] = param_1[6] + -0x10;
      lVar5 = param_1[6];
    } while (1 < (ulonglong)(lVar5 - (longlong)puVar4 >> 4));
  }
  uVar2 = puVar4[1];
  *param_2 = *puVar4;
  param_2[1] = uVar2;
  return param_2;
}


=== FUN_14003bea0 14003bea0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14003bea0(longlong param_1)

{
  undefined8 uVar1;
  undefined1 auStack_98 [32];
  undefined1 local_78 [16];
  undefined1 local_68 [64];
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_98;
  uVar1 = *(undefined8 *)(param_1 + 0x1a8);
  *(undefined1 *)(param_1 + 0xb14) = 1;
  FUN_140035e60(local_78,0xffffffffffffffff,L"%%.%df",4);
  FUN_14003c900(local_68,0xffffffffffffffff,local_78,(int)uVar1);
  FUN_1400fee54(param_1 + 0x2d8,local_68);
  uVar1 = *(undefined8 *)(param_1 + 0x1b0);
  FUN_140035e60(local_78,0xffffffffffffffff,L"%%.%df",4);
  FUN_14003c900(local_68,0xffffffffffffffff,local_78,(int)uVar1);
  FUN_1400fee54(param_1 + 0x760,local_68);
  uVar1 = *(undefined8 *)(param_1 + 0x1b8);
  FUN_140035e60(local_78,0xffffffffffffffff,L"%%.%df",4);
  FUN_14003c900(local_68,0xffffffffffffffff,local_78,(int)uVar1);
  FUN_1400fee54(param_1 + 0x3c0,local_68);
  uVar1 = *(undefined8 *)(param_1 + 0x1c0);
  FUN_140035e60(local_78,0xffffffffffffffff,L"%%.%df",4);
  FUN_14003c900(local_68,0xffffffffffffffff,local_78,(int)uVar1);
  FUN_1400fee54(param_1 + 0x4a8,local_68);
  uVar1 = *(undefined8 *)(param_1 + 0x1c8);
  FUN_140035e60(local_78,0xffffffffffffffff,L"%%.%df",4);
  FUN_14003c900(local_68,0xffffffffffffffff,local_78,(int)uVar1);
  FUN_1400fee54(param_1 + 0x590,local_68);
  uVar1 = *(undefined8 *)(param_1 + 0x1d0);
  FUN_140035e60(local_78,0xffffffffffffffff,L"%%.%df",4);
  FUN_14003c900(local_68,0xffffffffffffffff,local_78,(int)uVar1);
  FUN_1400fee54(param_1 + 0x678,local_68);
  FUN_14003c900(local_68,0xffffffffffffffff,&DAT_14034d018,*(undefined4 *)(param_1 + 0x1d8));
  FUN_1400fee54(param_1 + 0x848,local_68);
  *(undefined1 *)(param_1 + 0xb14) = 0;
  return;
}


=== FUN_14003b550 14003b550

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14003b550(longlong param_1)

{
  longlong *plVar1;
  longlong *plVar2;
  int *piVar3;
  longlong lVar4;
  double dVar5;
  double dVar6;
  longlong *plVar7;
  float fVar8;
  undefined4 uVar9;
  uint uVar10;
  int iVar11;
  undefined4 uVar12;
  longlong *plVar13;
  undefined8 uVar14;
  longlong lVar15;
  ulonglong uVar16;
  int iVar17;
  float fVar18;
  float fVar19;
  float fVar20;
  float fVar21;
  undefined1 auStack_1c8 [32];
  float local_1a8;
  float local_1a0;
  double local_198;
  longlong *local_190;
  undefined4 local_188;
  undefined4 local_184;
  undefined4 local_180;
  undefined4 local_17c;
  undefined4 local_178;
  undefined4 local_174;
  undefined4 local_170;
  undefined4 local_16c;
  undefined4 local_168;
  undefined4 local_164;
  undefined4 local_160;
  undefined4 local_15c;
  undefined8 local_158;
  longlong local_150;
  float *pfStack_148;
  float *local_140;
  undefined8 local_138;
  undefined8 uStack_130;
  undefined8 local_128;
  undefined8 uStack_120;
  undefined8 local_118;
  undefined8 uStack_110;
  undefined8 local_108;
  undefined8 uStack_100;
  longlong local_f8 [8];
  undefined **local_b8;
  undefined8 uStack_b0;
  undefined8 local_a8;
  longlong *local_a0;
  longlong *plStack_98;
  ulonglong local_90;
  
  local_90 = DAT_1403f19c0 ^ (ulonglong)auStack_1c8;
  lVar15 = param_1 + 0x1e0;
  plVar13 = (longlong *)FUN_140004430(lVar15,&local_198);
  lVar4 = *plVar13;
  plVar13 = (longlong *)FUN_1400f3188(0x20);
  if (plVar13 == (longlong *)0x0) {
    plVar13 = (longlong *)0x0;
    local_158 = 0;
  }
  else {
    *plVar13 = 0;
    plVar13[1] = 0;
    *(undefined4 *)(plVar13 + 1) = 1;
    *(undefined4 *)((longlong)plVar13 + 0xc) = 1;
    *plVar13 = (longlong)std::_Ref_count_obj2<Gdiplus::Graphics>::vftable;
    local_158 = 0;
    if (lVar4 != 0) {
      uVar9 = GdipGetImageGraphicsContext(*(undefined8 *)(lVar4 + 8),&local_158);
      *(undefined4 *)(plVar13 + 3) = uVar9;
    }
    plVar13[2] = local_158;
  }
  plVar7 = local_190;
  plVar1 = plVar13 + 2;
  local_a0 = plVar1;
  plStack_98 = plVar13;
  if (local_190 != (longlong *)0x0) {
    LOCK();
    plVar2 = local_190 + 1;
    lVar4 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*local_190)(local_190);
      LOCK();
      piVar3 = (int *)((longlong)plVar7 + 0xc);
      iVar11 = *piVar3;
      *piVar3 = *piVar3 + -1;
      UNLOCK();
      if (iVar11 == 1) {
        (**(code **)(*plVar7 + 8))(plVar7);
      }
    }
  }
  uVar14 = 0;
  if (lVar15 != 0) {
    uVar14 = *(undefined8 *)(param_1 + 0x220);
  }
  uVar10 = GetDpiForWindow(uVar14);
  iVar11 = GdipScaleWorldTransform
                     (*plVar1,(float)uVar10 / DAT_1403987c8,(float)uVar10 / DAT_1403987c8,0);
  if (iVar11 != 0) {
    *(int *)(plVar13 + 3) = iVar11;
  }
  FUN_1400045c0(lVar15,&local_158);
  fVar18 = DAT_140398794;
  fVar19 = (float)local_158;
  fVar20 = (float)local_158 - DAT_140398794;
  fVar8 = local_158._4_4_;
  fVar21 = local_158._4_4_ - DAT_140398794;
  iVar11 = GdipSetSmoothingMode(*plVar1,4);
  if (iVar11 != 0) {
    *(int *)(plVar13 + 3) = iVar11;
  }
  iVar11 = GdipGraphicsClear(*plVar1,0xff1f1f1f);
  if (iVar11 != 0) {
    *(int *)(plVar13 + 3) = iVar11;
  }
  uVar9 = DAT_140398690;
  uStack_130 = 0;
  local_138 = 0;
  uVar12 = GdipCreatePen1(0x20ffffff,DAT_140398690,0,&local_138);
  uStack_130 = CONCAT44(uStack_130._4_4_,uVar12);
  uStack_100 = 0;
  local_108 = 0;
  uVar12 = GdipCreatePen1(0xffffffff,uVar9,0,&local_108);
  uStack_100 = CONCAT44(uStack_100._4_4_,uVar12);
  uStack_110 = 0;
  local_118 = 0;
  uVar9 = GdipCreatePen1(0x3fffffff,uVar9,0,&local_118);
  uStack_110 = CONCAT44(uStack_110._4_4_,uVar9);
  uStack_b0 = 0;
  local_a8 = 0;
  local_b8 = Gdiplus::SolidBrush::vftable;
  local_158 = 0;
  uVar9 = GdipCreateSolidFill(0xa0ffffff,&local_158);
  uVar14 = local_158;
  local_a8 = CONCAT44(local_a8._4_4_,uVar9);
  uStack_b0 = local_158;
  uStack_120 = 0;
  local_128 = 0;
  uVar9 = GdipCreatePen1(0xffffffff,DAT_140398620,0,&local_128);
  uStack_120 = CONCAT44(uStack_120._4_4_,uVar9);
  local_1a0 = fVar8;
  local_1a8 = fVar18;
  iVar11 = GdipDrawLine(*plVar1,local_138,fVar18,0);
  if (iVar11 != 0) {
    *(int *)(plVar13 + 3) = iVar11;
  }
  local_1a0 = fVar8;
  local_1a8 = fVar20;
  iVar11 = GdipDrawLine(*plVar1,local_138,fVar20,0);
  if (iVar11 != 0) {
    *(int *)(plVar13 + 3) = iVar11;
  }
  local_1a0 = fVar18;
  local_1a8 = fVar19;
  iVar11 = GdipDrawLine(*plVar1,local_138,0,fVar18);
  if (iVar11 != 0) {
    *(int *)(plVar13 + 3) = iVar11;
  }
  local_1a8 = fVar19;
  local_1a0 = fVar21;
  iVar11 = GdipDrawLine(*plVar1,local_138,0,fVar21);
  if (iVar11 != 0) {
    *(int *)(plVar13 + 3) = iVar11;
  }
  FUN_14003bcc0(param_1,&local_188);
  local_1a0 = (float)local_184;
  local_1a8 = (float)local_188;
  iVar11 = GdipDrawLine(*plVar1,local_118,fVar18,fVar21);
  if (iVar11 != 0) {
    *(int *)(plVar13 + 3) = iVar11;
  }
  local_1a0 = (float)local_16c;
  local_1a8 = (float)local_170;
  iVar11 = GdipDrawLine(*plVar1,local_118,fVar20,fVar18);
  if (iVar11 != 0) {
    *(int *)(plVar13 + 3) = iVar11;
  }
  local_1a0 = (float)local_174;
  local_1a8 = (float)local_178;
  iVar11 = GdipFillEllipse(*plVar1,uVar14,local_180,local_17c);
  if (iVar11 != 0) {
    *(int *)(plVar13 + 3) = iVar11;
  }
  local_1a0 = (float)local_174;
  local_1a8 = (float)local_178;
  iVar11 = GdipDrawEllipse(*plVar1,local_128,local_180,local_17c);
  if (iVar11 != 0) {
    *(int *)(plVar13 + 3) = iVar11;
  }
  local_1a0 = (float)local_15c;
  local_1a8 = (float)local_160;
  iVar11 = GdipFillEllipse(*plVar1,uVar14,local_168,local_164);
  if (iVar11 != 0) {
    *(int *)(plVar13 + 3) = iVar11;
  }
  local_1a0 = (float)local_15c;
  local_1a8 = (float)local_160;
  iVar11 = GdipDrawEllipse(*plVar1,local_128,local_168,local_164);
  if (iVar11 != 0) {
    *(int *)(plVar13 + 3) = iVar11;
  }
  local_f8[0] = 0;
  local_f8[1] = 0;
  local_f8[2] = 0;
  local_f8[3] = 0;
  local_f8[4] = 0;
  local_f8[5] = 0;
  local_f8[6] = 0;
  local_f8[7] = 0;
  FUN_14003b250(param_1,local_f8);
  dVar6 = DAT_1403986e8;
  dVar5 = DAT_140398678;
  local_150 = 0;
  pfStack_148 = (float *)0x0;
  local_140 = (float *)0x0;
  iVar17 = 0;
  iVar11 = *(int *)(param_1 + 0x1d8);
  if (-1 < iVar11 + 1) {
    do {
      FUN_140008fe0(local_f8,&local_198,(double)iVar17 / (double)(iVar11 + 1));
      fVar19 = (float)((dVar5 - (double)(float)(double)local_190) * (double)fVar21 +
                      (double)(float)(double)local_190 * dVar6);
      fVar18 = (float)((double)fVar20 * (double)(float)local_198 +
                      (dVar5 - (double)(float)local_198) * dVar6);
      local_158 = CONCAT44(fVar19,fVar18);
      if (pfStack_148 == local_140) {
        FUN_14003c970(&local_150,pfStack_148,&local_158);
      }
      else {
        *pfStack_148 = fVar18;
        pfStack_148[1] = fVar19;
        pfStack_148 = pfStack_148 + 2;
      }
      iVar17 = iVar17 + 1;
      iVar11 = *(int *)(param_1 + 0x1d8);
    } while (iVar17 <= iVar11 + 1);
  }
  iVar11 = GdipDrawLines(*plVar1,local_108,local_150,(longlong)pfStack_148 - local_150 >> 3);
  if (iVar11 != 0) {
    *(int *)(plVar13 + 3) = iVar11;
  }
  InvalidateRect(*(HWND *)(param_1 + 0x220),(RECT *)0x0,0);
  if (local_150 != 0) {
    uVar16 = ((longlong)local_140 - local_150 >> 3) * 8;
    if (0xfff < uVar16) {
      if (0x1f < (local_150 - *(longlong *)(local_150 + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(*(longlong *)(local_150 + -8),uVar16 + 0x27);
      }
    }
    FUN_140004c40();
    local_150 = 0;
    pfStack_148 = (float *)0x0;
    local_140 = (float *)0x0;
  }
  if (local_f8[5] != 0) {
    uVar16 = local_f8[7] - local_f8[5] & 0xfffffffffffffff0;
    lVar15 = local_f8[5];
    if (0xfff < uVar16) {
      uVar16 = uVar16 + 0x27;
      lVar15 = *(longlong *)(local_f8[5] + -8);
      if (0x1f < (local_f8[5] - lVar15) - 8U) goto LAB_14003bcae;
    }
    FUN_140004c40(lVar15,uVar16);
    local_f8[5] = 0;
    local_f8[6] = 0;
    local_f8[7] = 0;
  }
  if (local_f8[0] != 0) {
    uVar16 = local_f8[2] - local_f8[0] & 0xfffffffffffffff0;
    if (0xfff < uVar16) {
      uVar16 = uVar16 + 0x27;
      lVar15 = *(longlong *)(local_f8[0] + -8);
      if (0x1f < (local_f8[0] - lVar15) - 8U) {
LAB_14003bcae:
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(lVar15,uVar16);
      }
    }
    FUN_140004c40();
    local_f8[0] = 0;
    local_f8[1] = 0;
    local_f8[2] = 0;
  }
  GdipDeletePen(local_128);
  GdipDeleteBrush(uVar14);
  GdipDeletePen(local_118);
  GdipDeletePen(local_108);
  GdipDeletePen(local_138);
  if (plVar13 != (longlong *)0x0) {
    LOCK();
    plVar1 = plVar13 + 1;
    lVar15 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar15 == 1) {
      (**(code **)*plVar13)(plVar13);
      LOCK();
      piVar3 = (int *)((longlong)plVar13 + 0xc);
      iVar11 = *piVar3;
      *piVar3 = *piVar3 + -1;
      UNLOCK();
      if (iVar11 == 1) {
        (**(code **)(*plVar13 + 8))(plVar13);
      }
    }
  }
  return;
}


=== FUN_14003c400 14003c400

undefined8 FUN_14003c400(longlong param_1,undefined8 param_2,longlong *param_3)

{
  longlong lVar1;
  short sVar2;
  int iVar3;
  longlong lVar4;
  uint uVar5;
  HWND pHVar6;
  undefined8 uVar7;
  undefined4 uVar8;
  float fVar9;
  float fVar10;
  float local_res8;
  float local_resc;
  undefined1 local_58 [8];
  float local_50;
  float local_4c;
  float local_48;
  float local_44;
  float local_38;
  float local_34;
  float local_30;
  float local_2c;
  
  lVar1 = param_1 + 0x1e0;
  if (*param_3 == lVar1) {
    iVar3 = (int)param_3[1];
    if (iVar3 == 0x200) {
      lVar4 = param_3[3];
      sVar2 = *(short *)((longlong)param_3 + 0x1a);
      if (lVar1 == 0) {
        uVar7 = 0;
      }
      else {
        uVar7 = *(undefined8 *)(param_1 + 0x220);
      }
      uVar5 = GetDpiForWindow(uVar7);
      fVar9 = (float)uVar5 / DAT_1403987c8;
      FUN_1400045c0(lVar1,&local_res8);
      fVar10 = (float)(((double)(int)((float)(int)(short)lVar4 / fVar9) - DAT_1403986e8) /
                      ((double)(local_res8 - DAT_140398794) - DAT_1403986e8));
      fVar9 = (float)(((double)(int)((float)(int)sVar2 / fVar9) -
                      (double)(local_resc - DAT_140398794)) /
                     (DAT_1403986e8 - (double)(local_resc - DAT_140398794)));
      if (*(int *)(param_1 + 0xb10) == 1) {
        *(double *)(param_1 + 0x1b8) = (double)fVar10;
        *(double *)(param_1 + 0x1c0) = (double)fVar9;
      }
      else {
        if (*(int *)(param_1 + 0xb10) != 2) {
          return 0;
        }
        *(double *)(param_1 + 0x1c8) = (double)fVar10;
        *(double *)(param_1 + 0x1d0) = (double)fVar9;
      }
      FUN_14003b550(param_1);
    }
    else if (iVar3 == 0x201) {
      lVar4 = param_3[3];
      uVar8 = 0;
      sVar2 = *(short *)((longlong)param_3 + 0x1a);
      uVar7 = 0;
      if (lVar1 != 0) {
        uVar7 = *(undefined8 *)(param_1 + 0x220);
      }
      uVar5 = GetDpiForWindow(uVar7);
      fVar10 = (float)uVar5 / DAT_1403987c8;
      FUN_14003bcc0(param_1,local_58);
      fVar9 = (float)(int)((float)(int)sVar2 / fVar10);
      fVar10 = (float)(int)((float)(int)(short)lVar4 / fVar10);
      if ((((fVar10 < local_50) || (local_50 + local_48 <= fVar10)) || (fVar9 < local_4c)) ||
         (local_4c + local_44 <= fVar9)) {
        if (((local_38 <= fVar10) && (fVar10 < local_30 + local_38)) &&
           ((local_34 <= fVar9 && (fVar9 < local_2c + local_34)))) {
          uVar8 = 2;
        }
      }
      else {
        uVar8 = 1;
      }
      *(undefined4 *)(param_1 + 0xb10) = uVar8;
      pHVar6 = SetCapture(*(HWND *)(param_1 + 0x220));
      CWnd::FromHandle(pHVar6);
    }
    else if (iVar3 == 0x202) {
      if (*(int *)(param_1 + 0xb10) != 0) {
        FUN_14003bea0(param_1);
      }
      *(undefined4 *)(param_1 + 0xb10) = 0;
      ReleaseCapture();
    }
  }
  return 0;
}


=== FUN_14003c6a0 14003c6a0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14003c6a0(longlong param_1)

{
  int *piVar1;
  int iVar2;
  longlong *plVar3;
  undefined8 uVar4;
  undefined1 auStack_38 [32];
  longlong local_18;
  ulonglong local_10;
  
  local_10 = DAT_1403f19c0 ^ (ulonglong)auStack_38;
  if (((*(char *)(param_1 + 0xb14) == '\0') && (param_1 != -0x1e0)) &&
     (*(longlong *)(param_1 + 0x220) != 0)) {
    local_18 = 0;
    plVar3 = (longlong *)FUN_140101490();
    if (plVar3 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
      FUN_140005e10(0x80004005);
    }
    local_18 = (**(code **)(*plVar3 + 0x18))(plVar3);
    local_18 = local_18 + 0x18;
    FUN_1400f634c(param_1 + 0x2d8,&local_18);
    uVar4 = FUN_1402ad1bc(local_18);
    *(undefined8 *)(param_1 + 0x1a8) = uVar4;
    FUN_1400f634c(param_1 + 0x760,&local_18);
    uVar4 = FUN_1402ad1bc(local_18);
    *(undefined8 *)(param_1 + 0x1b0) = uVar4;
    FUN_1400f634c(param_1 + 0x3c0,&local_18);
    uVar4 = FUN_1402ad1bc(local_18);
    *(undefined8 *)(param_1 + 0x1b8) = uVar4;
    FUN_1400f634c(param_1 + 0x4a8,&local_18);
    uVar4 = FUN_1402ad1bc(local_18);
    *(undefined8 *)(param_1 + 0x1c0) = uVar4;
    FUN_1400f634c(param_1 + 0x590,&local_18);
    uVar4 = FUN_1402ad1bc(local_18);
    *(undefined8 *)(param_1 + 0x1c8) = uVar4;
    FUN_1400f634c(param_1 + 0x678,&local_18);
    uVar4 = FUN_1402ad1bc(local_18);
    *(undefined8 *)(param_1 + 0x1d0) = uVar4;
    FUN_1400f634c(param_1 + 0x848,&local_18);
    iVar2 = FUN_1402a8c84(local_18);
    *(int *)(param_1 + 0x1d8) = iVar2;
    if (iVar2 < 1) {
      *(undefined4 *)(param_1 + 0x1d8) = 1;
    }
    else if (0x1e < iVar2) {
      *(undefined4 *)(param_1 + 0x1d8) = 0x1e;
    }
    FUN_14003b550(param_1);
    LOCK();
    piVar1 = (int *)(local_18 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_18 + -0x18) + 8))();
    }
  }
  return;
}


=== FUN_14003c870 14003c870

void FUN_14003c870(longlong param_1)

{
  undefined8 uVar1;
  undefined8 uVar2;
  undefined8 uVar3;
  LRESULT LVar4;
  longlong lVar5;
  
  LVar4 = SendMessageW(*(HWND *)(param_1 + 0xa60),0x147,0,0);
  if ((int)LVar4 < 1) {
    return;
  }
  lVar5 = (longlong)(int)LVar4;
  uVar3 = *(undefined8 *)(lVar5 * 0x28 + 0x1403f2810);
  uVar1 = *(undefined8 *)(&DAT_1403f2818 + lVar5 * 0x28);
  uVar2 = *(undefined8 *)(&DAT_1403f2800 + lVar5 * 0x28);
  *(undefined **)(param_1 + 0x1c0) = (&PTR_u_Events_1403f2808)[lVar5 * 5];
  *(undefined8 *)(param_1 + 0x1c8) = uVar3;
  *(undefined8 *)(param_1 + 0x1b8) = uVar2;
  *(undefined8 *)(param_1 + 0x1d0) = uVar1;
  FUN_14003bea0(param_1);
  FUN_14003b550(param_1);
  return;
}


