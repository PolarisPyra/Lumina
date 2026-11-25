=== FUN_1400b82e0 1400b82e0

void FUN_1400b82e0(longlong param_1,uint param_2,undefined8 param_3,undefined8 param_4,
                  undefined4 param_5)

{
  FUN_1400f50dc(param_1,*(undefined8 *)(param_1 + 0xe8),0,param_2 | 0x40000000,param_3,param_4,
                param_5,0);
  return;
}


=== FUN_1400b8320 1400b8320

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1400b8320(longlong param_1)

{
  ulonglong uVar1;
  int *piVar2;
  float fVar3;
  double dVar4;
  longlong lVar5;
  int iVar6;
  int iVar7;
  undefined4 uVar8;
  uint uVar9;
  int iVar10;
  HPAINTBUFFER hBufferedPaint;
  undefined4 *puVar11;
  longlong lVar12;
  undefined8 uVar13;
  int *piVar14;
  longlong lVar16;
  longlong lVar15;
  int iVar17;
  longlong lVar18;
  double dVar19;
  double dVar20;
  float fVar21;
  float fVar22;
  double dVar23;
  float fVar24;
  double dVar25;
  float fVar26;
  float fVar27;
  undefined1 auStackY_2d8 [32];
  float local_2a0;
  float local_29c;
  float local_298;
  float local_294;
  undefined8 local_290;
  float local_288;
  float local_284;
  int local_280;
  undefined8 local_278;
  tagRECT local_268;
  longlong local_258;
  longlong local_250;
  undefined8 local_248;
  HDC local_240;
  longlong local_238;
  float *pfStack_230;
  float *local_228;
  longlong local_220;
  float *pfStack_218;
  float *local_210;
  longlong local_208;
  undefined8 uStack_200;
  undefined8 local_1f8;
  undefined8 uStack_1f0;
  undefined8 local_1e8;
  undefined8 uStack_1e0;
  undefined8 local_1d8;
  undefined8 uStack_1d0;
  undefined8 local_1c8;
  undefined8 uStack_1c0;
  undefined **local_1b8;
  longlong lStack_1b0;
  undefined8 local_1a8;
  undefined **local_1a0;
  undefined8 uStack_198;
  undefined8 local_190;
  undefined **local_188;
  longlong lStack_180;
  undefined8 local_178;
  undefined **local_170;
  longlong lStack_168;
  undefined8 local_160;
  undefined8 local_158;
  HDC pHStack_150;
  undefined8 local_148;
  undefined8 uStack_140;
  undefined8 local_138;
  undefined8 uStack_130;
  undefined8 local_128;
  undefined8 uStack_120;
  undefined8 local_118;
  undefined8 uStack_110;
  undefined8 local_108;
  undefined8 uStack_100;
  undefined8 local_f8;
  undefined8 uStack_f0;
  undefined8 local_e8;
  undefined8 uStack_e0;
  ulonglong local_d8;
  
  local_d8 = DAT_1403f19c0 ^ (ulonglong)auStackY_2d8;
  local_158 = 0;
  pHStack_150 = (HDC)0x0;
  local_148 = 0;
  uStack_140 = 0;
  local_138 = 0;
  uStack_130 = 0;
  local_128 = 0;
  uStack_120 = 0;
  local_118 = 0;
  uStack_110 = 0;
  local_108 = 0;
  uStack_100 = 0;
  local_f8 = 0;
  uStack_f0 = 0;
  FUN_1400fc23c(&local_158,param_1);
  local_268.left = 0;
  local_268.top = 0;
  local_268.right = 0;
  local_268.bottom = 0;
  GetClientRect(*(HWND *)(param_1 + 0x40),&local_268);
  hBufferedPaint =
       BeginBufferedPaint(pHStack_150,&local_268,BPBF_TOPDOWNDIB,(BP_PAINTPARAMS *)0x0,&local_240);
  if ((local_240 != (HDC)0x0) && (hBufferedPaint != (HPAINTBUFFER)0x0)) {
    local_208 = 0;
    uStack_200 = 0;
    local_258 = 0;
    iVar6 = GdipCreateFromHDC(local_240,&local_258);
    lVar18 = local_258;
    local_208 = local_258;
    iVar7 = GdipSetSmoothingMode(local_258,4);
    if (iVar7 != 0) {
      iVar6 = iVar7;
    }
    uStack_1e0 = 0;
    local_1e8 = 0;
    uVar8 = GdipCreatePen1(0xff555555);
    uStack_1e0 = CONCAT44(uStack_1e0._4_4_,uVar8);
    uStack_1c0 = 0;
    local_1c8 = 0;
    uVar8 = GdipCreatePen1(0xff222222);
    uStack_1c0 = CONCAT44(uStack_1c0._4_4_,uVar8);
    uStack_1d0 = 0;
    local_1d8 = 0;
    uVar8 = GdipCreatePen1(0xffff0000);
    uStack_1d0 = CONCAT44(uStack_1d0._4_4_,uVar8);
    iVar7 = GdipGraphicsClear(lVar18,0xff000000);
    if (iVar7 != 0) {
      iVar6 = iVar7;
    }
    uVar9 = GetDpiForWindow(*(undefined8 *)(param_1 + 0x40));
    dVar4 = DAT_140398678;
    fVar3 = DAT_1403985ec;
    fVar27 = (float)((double)uVar9 / _DAT_140398700);
    local_268.left = local_268.left + 0x40;
    local_268.right = local_268.right + -0x40;
    iVar17 = local_268.top + 0x14;
    iVar7 = local_268.bottom + -0x14;
    uVar9 = 0;
    local_280 = iVar17;
    do {
      dVar23 = (double)((float)(int)uVar9 * fVar3);
      FUN_1402a8ee4((double)local_268.right * dVar23 + (double)local_268.left * (dVar4 - dVar23));
      dVar23 = (double)FUN_1402a8ee4((double)local_268.left * (dVar4 - dVar23) +
                                     (double)local_268.right * dVar23);
      uVar13 = local_1c8;
      if ((uVar9 & 1) == 0) {
        uVar13 = local_1e8;
      }
      iVar10 = GdipDrawLineI(lVar18,uVar13,(int)dVar23,local_268.top);
      if (iVar10 != 0) {
        iVar6 = iVar10;
      }
      uVar9 = uVar9 + 1;
    } while ((int)uVar9 < 0x11);
    iVar10 = GdipDrawLineI(lVar18,local_1d8,local_268.left,iVar7);
    if (iVar10 != 0) {
      iVar6 = iVar10;
    }
    iVar10 = GdipDrawLineI(lVar18,local_1e8,local_268.left,iVar17);
    dVar23 = DAT_140398720;
    if (iVar10 != 0) {
      iVar6 = iVar10;
    }
    uStack_200 = CONCAT44(uStack_200._4_4_,iVar6);
    local_278 = *(longlong *)(param_1 + 0xf8);
    local_290 = *(int **)(param_1 + 0xf0);
    if (1 < (ulonglong)((local_278 - (longlong)local_290) / 0xc)) {
      uStack_198 = 0;
      local_190 = 0;
      dVar19 = (double)iVar7;
      dVar25 = (double)iVar17;
      local_258 = (ulonglong)
                  (uint)(float)((dVar4 - (double)(float)((double)local_290[2] / DAT_140398720)) *
                                dVar19 + dVar25 * (double)(float)((double)local_290[2] /
                                                                 DAT_140398720)) << 0x20;
      dVar20 = (double)(float)((double)*(int *)(local_278 + -4) / DAT_140398720);
      local_250 = (ulonglong)(uint)(float)((dVar4 - dVar20) * dVar19 + dVar20 * dVar25) << 0x20;
      local_1a0 = Gdiplus::LinearGradientBrush::vftable;
      local_248 = 0;
      iVar17 = GdipCreateLineBrush(&local_250,&local_258,0xff000000);
      uVar13 = local_248;
      uStack_198 = local_248;
      uStack_1f0 = 0;
      local_1f8 = 0;
      local_190._0_4_ = iVar17;
      uVar8 = GdipCreatePen1(0xffcccccc);
      uStack_1f0 = CONCAT44(uStack_1f0._4_4_,uVar8);
      lStack_180 = 0;
      local_178 = 0;
      local_188 = Gdiplus::SolidBrush::vftable;
      local_250 = 0;
      uVar8 = GdipCreateSolidFill(0xff00eeff,&local_250);
      local_178 = CONCAT44(local_178._4_4_,uVar8);
      lStack_180 = local_250;
      lStack_1b0 = 0;
      local_1a8 = 0;
      local_1b8 = Gdiplus::SolidBrush::vftable;
      local_258 = 0;
      uVar8 = GdipCreateSolidFill(0xff0033ee,&local_258);
      local_1a8 = CONCAT44(local_1a8._4_4_,uVar8);
      lStack_1b0 = local_258;
      lStack_168 = 0;
      local_160 = 0;
      local_170 = Gdiplus::SolidBrush::vftable;
      local_258 = 0;
      uVar8 = GdipCreateSolidFill(0xffeeeeee,&local_258);
      local_160 = CONCAT44(local_160._4_4_,uVar8);
      lStack_168 = local_258;
      local_e8 = _DAT_140398930;
      uStack_e0 = _UNK_140398938;
      puVar11 = (undefined4 *)thunk_FUN_1400f3188();
      if (puVar11 == (undefined4 *)0x0) {
        local_190 = CONCAT44(local_190._4_4_,3);
      }
      else {
        *puVar11 = 0xaca54fd7;
        puVar11[1] = 0xac00ffff;
        puVar11[2] = 0xac00ffff;
        puVar11[3] = 0xacd64faf;
        iVar10 = GdipSetLinePresetBlend(uVar13,puVar11,&local_e8,4);
        if (iVar10 != 0) {
          iVar17 = iVar10;
        }
        local_190 = CONCAT44(local_190._4_4_,iVar17);
        FUN_140004c40();
      }
      fVar26 = DAT_14039860c;
      local_220 = 0;
      pfStack_218 = (float *)0x0;
      local_210 = (float *)0x0;
      local_238 = 0;
      pfStack_230 = (float *)0x0;
      local_228 = (float *)0x0;
      piVar14 = *(int **)(param_1 + 0xf0);
      piVar2 = *(int **)(param_1 + 0xf8);
      if (piVar14 != piVar2) {
        do {
          fVar21 = (float)((dVar4 - (double)(float)((double)piVar14[2] / dVar23)) * dVar19 +
                          (double)(float)((double)piVar14[2] / dVar23) * dVar25);
          dVar20 = (double)((float)(*piVar14 + piVar14[1]) * fVar3);
          local_2a0 = (float)((dVar4 - dVar20) * (double)local_268.left +
                             (double)local_268.right * dVar20);
          local_29c = fVar21;
          if (pfStack_218 == local_210) {
            FUN_14003c970(&local_220,pfStack_218,&local_2a0);
          }
          else {
            *pfStack_218 = local_2a0;
            pfStack_218[1] = fVar21;
            pfStack_218 = pfStack_218 + 2;
          }
          dVar20 = (double)(((float)piVar14[1] * fVar26 + (float)*piVar14) * fVar3);
          local_298 = (float)((dVar4 - dVar20) * (double)local_268.left +
                             (double)local_268.right * dVar20) + (float)(int)(fVar27 + fVar27);
          local_294 = fVar21;
          if (pfStack_230 == local_228) {
            FUN_14003c970(&local_238,pfStack_230,&local_298);
          }
          else {
            *pfStack_230 = local_298;
            pfStack_230[1] = fVar21;
            pfStack_230 = pfStack_230 + 2;
          }
        } while ((0.0 <= fVar21) && (piVar14 = piVar14 + 3, piVar14 != piVar2));
      }
      lVar5 = local_278;
      dVar20 = (double)(float)((double)*(int *)(local_278 + -4) / dVar23);
      fVar21 = (float)((dVar4 - dVar20) * dVar19 + dVar20 * dVar25);
      lVar12 = *(longlong *)(param_1 + 0xf0);
      if (*(longlong *)(param_1 + 0xf8) != lVar12) {
        lVar16 = *(longlong *)(param_1 + 0xf8);
        do {
          lVar15 = lVar16 + -0xc;
          local_278 = *(longlong *)(lVar16 + -0xc);
          fVar22 = fVar21;
          if (lVar15 == lVar12) {
LAB_1400b8af5:
            fVar24 = (float)(int)local_278;
            dVar20 = (double)(fVar24 * fVar3);
            local_298 = (float)((dVar4 - dVar20) * (double)local_268.left +
                               (double)local_268.right * dVar20);
            local_294 = fVar21;
            if (pfStack_218 == local_210) {
              FUN_14003c970(&local_220,pfStack_218,&local_298);
            }
            else {
              *pfStack_218 = local_298;
              pfStack_218[1] = fVar21;
              pfStack_218 = pfStack_218 + 2;
            }
            dVar20 = (double)(((float)local_278._4_4_ * fVar26 + fVar24) * fVar3);
            local_2a0 = (float)((dVar4 - dVar20) * (double)local_268.left +
                               (double)local_268.right * dVar20) - (float)(int)(fVar27 + fVar27);
            local_29c = fVar21;
            if (pfStack_230 == local_228) {
              FUN_14003c970(&local_238,pfStack_230,&local_2a0);
            }
            else {
              *pfStack_230 = local_2a0;
              pfStack_230[1] = fVar21;
              pfStack_230 = pfStack_230 + 2;
            }
          }
          else {
            dVar20 = (double)(float)((double)*(int *)(lVar16 + -0x10) / dVar23);
            fVar22 = (float)((dVar4 - dVar20) * dVar19 + dVar25 * dVar20);
            if (0.0 <= fVar22) goto LAB_1400b8af5;
          }
          fVar21 = fVar22;
          lVar12 = *(longlong *)(param_1 + 0xf0);
          lVar16 = lVar15;
        } while (lVar15 != lVar12);
      }
      uVar13 = local_248;
      iVar17 = GdipFillPolygon(lVar18,local_248,local_220,(longlong)pfStack_218 - local_220 >> 3);
      lVar12 = local_250;
      if (iVar17 != 0) {
        iVar6 = iVar17;
      }
      iVar17 = GdipFillPolygon(lVar18,local_250,local_238,(longlong)pfStack_230 - local_238 >> 3);
      piVar14 = local_290;
      if (iVar17 != 0) {
        iVar6 = iVar17;
      }
      fVar27 = fVar27 * DAT_14039875c;
      dVar20 = (double)local_280;
      uStack_200._0_4_ = iVar6;
      dVar19 = (double)FUN_1402a8ee4((dVar4 - (double)local_290[2] / dVar23) * (double)iVar7 +
                                     dVar20 * ((double)local_290[2] / dVar23));
      local_288 = (float)((local_268.right - local_268.left) * piVar14[1]) * fVar3;
      fVar26 = (float)(int)fVar27;
      fVar27 = fVar26 * DAT_14039860c;
      local_290 = (int *)CONCAT44((float)(int)dVar19 - fVar27,
                                  (float)((dVar4 - (double)((float)*piVar14 * fVar3)) *
                                          (double)local_268.left +
                                         (double)local_268.right * (double)((float)*piVar14 * fVar3)
                                         ));
      local_284 = fVar26;
      FUN_1400b7ca0(&local_208,&local_1f8,&local_1b8,&local_290);
      dVar19 = (double)(((DAT_140398620 - (float)(&DAT_140348d60)[piVar14[1]]) * (float)piVar14[1] *
                         DAT_14039860c + (float)*piVar14) * fVar3);
      FUN_1402a8ee4((dVar4 - dVar19) * (double)local_268.left + (double)local_268.right * dVar19);
      lVar18 = local_258;
      iVar6 = GdipFillRectangle(local_208,local_258);
      if (iVar6 != 0) {
        uStack_200._0_4_ = iVar6;
      }
      dVar23 = (double)*(int *)(lVar5 + -4) / dVar23;
      dVar23 = (double)FUN_1402a8ee4((dVar4 - dVar23) * (double)iVar7 + dVar20 * dVar23);
      local_288 = (float)((local_268.right - local_268.left) * *(int *)(lVar5 + -8)) * fVar3;
      dVar19 = (double)((float)*(int *)(lVar5 + -0xc) * fVar3);
      local_290 = (int *)CONCAT44((float)(int)dVar23 - fVar27,
                                  (float)((dVar4 - dVar19) * (double)local_268.left +
                                         (double)local_268.right * dVar19));
      local_284 = fVar26;
      FUN_1400b7ca0(&local_208,&local_1f8,&local_1b8,&local_290);
      if (local_238 != 0) {
        uVar1 = ((longlong)local_228 - local_238 >> 3) * 8;
        if (0xfff < uVar1) {
          if (0x1f < (local_238 - *(longlong *)(local_238 + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
            FUN_1402a2d34(*(longlong *)(local_238 + -8),uVar1 + 0x27);
          }
        }
        FUN_140004c40();
        local_238 = 0;
        pfStack_230 = (float *)0x0;
        local_228 = (float *)0x0;
      }
      if (local_220 != 0) {
        uVar1 = ((longlong)local_210 - local_220 >> 3) * 8;
        if (0xfff < uVar1) {
          if (0x1f < (local_220 - *(longlong *)(local_220 + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
            FUN_1402a2d34(*(longlong *)(local_220 + -8),uVar1 + 0x27);
          }
        }
        FUN_140004c40();
        local_220 = 0;
        pfStack_218 = (float *)0x0;
        local_210 = (float *)0x0;
      }
      GdipDeleteBrush(lVar18);
      GdipDeleteBrush(lStack_1b0);
      GdipDeleteBrush(lVar12);
      GdipDeletePen(local_1f8);
      GdipDeleteBrush(uVar13);
      lVar18 = local_208;
    }
    BufferedPaintSetAlpha(hBufferedPaint,&local_268,0xff);
    EndBufferedPaint(hBufferedPaint,1);
    GdipDeletePen(local_1d8);
    GdipDeletePen(local_1c8);
    GdipDeletePen(local_1e8);
    GdipDeleteGraphics(lVar18);
  }
  FUN_1400fc3a0(&local_158);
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


