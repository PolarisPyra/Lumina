=== FUN_140050f20 140050f20

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

longlong * FUN_140050f20(longlong *param_1,longlong *param_2)

{
  int *piVar1;
  longlong *plVar2;
  longlong lVar3;
  longlong lVar4;
  longlong *plVar5;
  bool bVar6;
  double dVar7;
  undefined4 uVar8;
  int iVar9;
  int iVar10;
  undefined8 *puVar11;
  undefined8 *puVar12;
  undefined4 *puVar13;
  undefined8 *puVar14;
  int iVar15;
  int *piVar16;
  ulonglong uVar17;
  uint uVar18;
  int *piVar19;
  int iVar20;
  int iVar21;
  int iVar22;
  double dVar23;
  float fVar24;
  undefined1 auStack_1d8 [32];
  ulonglong local_1b8;
  longlong **local_1b0;
  int local_1a8;
  ulonglong local_1a0;
  uint local_198;
  int local_194;
  uint local_190;
  int local_18c;
  int local_188;
  int local_184;
  undefined8 local_180;
  undefined8 uStack_178;
  undefined8 local_170;
  undefined8 local_168;
  longlong local_160;
  longlong *local_150;
  undefined1 local_148 [32];
  longlong local_128;
  longlong *local_120;
  undefined **local_118;
  undefined8 *puStack_110;
  undefined8 local_108;
  undefined8 uStack_100;
  undefined8 local_f8;
  undefined8 uStack_f0;
  undefined8 local_e8;
  undefined8 *puStack_e0;
  undefined8 *local_d8;
  undefined8 *puStack_d0;
  undefined8 *local_c8;
  undefined8 uStack_c0;
  int *local_b8;
  int *piStack_b0;
  int *local_a8;
  undefined8 local_a0;
  undefined8 uStack_98;
  undefined8 local_90;
  undefined8 uStack_88;
  longlong *local_80;
  undefined8 uStack_78;
  ulonglong local_70;
  
  local_70 = DAT_1403f19c0 ^ (ulonglong)auStack_1d8;
  iVar22 = 0;
  local_184 = (int)param_1[1] * *(int *)((longlong)param_1 + 0xc) + (int)param_1[3] * 2;
  local_118 = ChuniChartBitmapExporterContext::vftable;
  puStack_110 = (undefined8 *)0x0;
  local_108 = 0;
  uStack_100 = 0;
  local_f8 = 0;
  uStack_f0 = 0;
  local_e8 = 0;
  puStack_e0 = (undefined8 *)0x0;
  local_d8 = (undefined8 *)0x0;
  puStack_d0 = (undefined8 *)0x0;
  local_c8 = (undefined8 *)0x0;
  uStack_c0 = 0;
  local_150 = param_2;
  local_80 = param_2;
  FUN_140050d40(&local_118,
                *(int *)((longlong)param_1 + 0x14) +
                ((int)param_1[2] + *(int *)((longlong)param_1 + 0x14)) * 8);
  local_180 = 0;
  uStack_178 = 0;
  local_170 = 0;
  local_168 = 0;
  FUN_140003b50(&local_180,L"data/note_icons.png",0x13);
  puVar11 = (undefined8 *)FUN_14000ce10(local_148,param_1 + 9,&local_180);
  if (7 < (ulonglong)puVar11[3]) {
    puVar11 = (undefined8 *)*puVar11;
  }
  puVar12 = (undefined8 *)GdipAlloc(0x18);
  if (puVar12 == (undefined8 *)0x0) {
    puVar12 = (undefined8 *)0x0;
  }
  else {
    puVar12[1] = 0;
    puVar12[2] = 0;
    *puVar12 = Gdiplus::Bitmap::vftable;
    local_128 = 0;
    uVar8 = GdipCreateBitmapFromFile(puVar11,&local_128);
    *(undefined4 *)(puVar12 + 2) = uVar8;
    puVar12[1] = local_128;
  }
  puVar11 = puStack_e0;
  if (puStack_e0 != (undefined8 *)0x0) {
    puVar14 = (undefined8 *)*puStack_e0;
    puStack_e0 = puVar12;
    (*(code *)*puVar14)(puVar11,1);
    puVar12 = puStack_e0;
  }
  puStack_e0 = puVar12;
  FUN_140002a40(local_148);
  FUN_140002a40(&local_180);
  local_128 = 0x3f80000000000000;
  local_1a0 = 0;
  puVar11 = (undefined8 *)GdipAlloc(0x18);
  if (puVar11 == (undefined8 *)0x0) {
    puVar11 = (undefined8 *)0x0;
  }
  else {
    puVar11[1] = 0;
    puVar11[2] = 6;
    *puVar11 = Gdiplus::LinearGradientBrush::vftable;
    local_120 = (longlong *)0x0;
    local_1b0 = &local_120;
    local_1b8 = local_1b8 & 0xffffffff00000000;
    uVar8 = GdipCreateLineBrush(&local_1a0,&local_128,0xff000000);
    *(undefined4 *)(puVar11 + 2) = uVar8;
    puVar11[1] = local_120;
  }
  puVar12 = local_d8;
  if (local_d8 != (undefined8 *)0x0) {
    puVar14 = (undefined8 *)*local_d8;
    local_d8 = puVar11;
    (*(code *)*puVar14)(puVar12,1);
    puVar11 = local_d8;
  }
  local_d8 = puVar11;
  puVar11 = local_d8;
  local_80 = _DAT_140398930;
  uStack_78 = _UNK_140398938;
  puVar13 = (undefined4 *)thunk_FUN_1400f3188(0x10);
  iVar20 = 4;
  local_194 = 4;
  if (puVar13 == (undefined4 *)0x0) {
    *(undefined4 *)(puVar11 + 2) = 3;
  }
  else {
    *puVar13 = 0xaca54fd7;
    puVar13[1] = 0xac00ffff;
    puVar13[2] = 0xac00ffff;
    puVar13[3] = 0xacd64faf;
    iVar9 = GdipSetLinePresetBlend(puVar11[1],puVar13,&local_80,4);
    if (iVar9 != 0) {
      *(int *)(puVar11 + 2) = iVar9;
    }
    FUN_140004c40(puVar13);
  }
  local_128 = 0x3f80000000000000;
  local_1a0 = 0;
  puVar11 = (undefined8 *)GdipAlloc(0x18);
  if (puVar11 == (undefined8 *)0x0) {
    puVar11 = (undefined8 *)0x0;
  }
  else {
    puVar11[1] = 0;
    puVar11[2] = 6;
    *puVar11 = Gdiplus::LinearGradientBrush::vftable;
    local_120 = (longlong *)0x0;
    local_1b0 = &local_120;
    local_1b8 = local_1b8 & 0xffffffff00000000;
    uVar8 = GdipCreateLineBrush(&local_1a0,&local_128,0xff000000);
    *(undefined4 *)(puVar11 + 2) = uVar8;
    puVar11[1] = local_120;
  }
  puVar12 = puStack_d0;
  if (puStack_d0 != (undefined8 *)0x0) {
    puVar14 = (undefined8 *)*puStack_d0;
    puStack_d0 = puVar11;
    (*(code *)*puVar14)(puVar12,1);
    puVar11 = puStack_d0;
  }
  puStack_d0 = puVar11;
  puVar11 = puStack_d0;
  local_80 = _DAT_140398930;
  uStack_78 = _UNK_140398938;
  puVar13 = (undefined4 *)thunk_FUN_1400f3188(0x10);
  if (puVar13 == (undefined4 *)0x0) {
    *(undefined4 *)(puVar11 + 2) = 3;
  }
  else {
    *puVar13 = 0xacd850ad;
    puVar13[1] = 0xacffe400;
    puVar13[2] = 0xacffe400;
    puVar13[3] = 0xaca64fd6;
    iVar9 = GdipSetLinePresetBlend(puVar11[1],puVar13,&local_80,4);
    if (iVar9 != 0) {
      *(int *)(puVar11 + 2) = iVar9;
    }
    FUN_140004c40(puVar13);
  }
  local_108 = CONCAT44(local_108._4_4_,*(undefined4 *)((longlong)param_1 + 0x14));
  uStack_88 = 0;
  local_90 = 0;
  uVar8 = GdipCreatePen1(0xff808080);
  uStack_88 = CONCAT44(uStack_88._4_4_,uVar8);
  uStack_98 = 0;
  local_a0 = 0;
  uVar8 = GdipCreatePen1(0xff404040);
  dVar7 = DAT_140398678;
  uStack_98 = CONCAT44(uStack_98._4_4_,uVar8);
  local_18c = *(int *)((longlong)param_1 + 0xc) * 0x780;
  fVar24 = (float)local_18c;
  local_188 = (int)((fVar24 / (float)(int)param_1[1]) * (float)*(int *)((longlong)param_1 + 0xc) *
                   (float)(int)param_1[3]);
  iVar10 = 0;
  local_120 = (longlong *)CONCAT44(local_120._4_4_,*(int *)(param_1[5] + 800));
  uVar18 = 0;
  local_1a0 = 0;
  local_80 = (longlong *)0x0;
  iVar9 = 4;
  local_1a8 = 4;
  iVar21 = 0;
  uVar17 = 0x780;
  local_198 = 0x780;
  local_b8 = (int *)0x0;
  piStack_b0 = (int *)0x0;
  local_a8 = (int *)0x0;
  local_160 = 0;
  local_128 = 0;
  iVar15 = *(int *)(param_1[5] + 800);
  do {
    local_190 = uVar18 & 0xff;
    if (iVar15 < iVar22) {
      local_190 = 1;
    }
    lVar3 = param_1[5];
    if (local_1a0 < (ulonglong)(*(longlong *)(lVar3 + 0x378) - *(longlong *)(lVar3 + 0x370) >> 4)) {
      lVar4 = *(longlong *)(*(longlong *)(lVar3 + 0x370) + local_128);
      if (*(int *)(lVar4 + 0x20) == iVar21) {
        iVar20 = *(int *)(lVar4 + 0x24);
        iVar9 = *(int *)(lVar4 + 0x28);
        uVar17 = (longlong)(iVar20 * 0x780) / (longlong)iVar9;
        local_198 = (uint)uVar17;
        uVar17 = uVar17 & 0xffffffff;
        local_1a0 = local_1a0 + 1;
        local_128 = local_128 + 0x10;
        local_1a8 = iVar9;
        local_194 = iVar20;
      }
    }
    bVar6 = false;
    if ((local_80 < (longlong *)(*(longlong *)(lVar3 + 0x3a8) - *(longlong *)(lVar3 + 0x3a0) >> 4))
       && (*(int *)(*(longlong *)(*(longlong *)(lVar3 + 0x3a0) + local_160) + 0x20) == iVar21)) {
      bVar6 = true;
      local_80 = (longlong *)((longlong)local_80 + 1);
      local_160 = local_160 + 0x10;
    }
    if (((char)local_190 == '\0') && (((int)uVar17 - iVar10) + iVar22 <= local_18c)) {
      if (bVar6) goto LAB_140051440;
    }
    else {
LAB_140051440:
      local_f8 = CONCAT44(iVar22,iVar10);
      local_e8 = CONCAT44(local_e8._4_4_,iVar22 + local_188);
      uStack_f0 = CONCAT44(iVar10 - local_188,iVar22 - iVar10);
      iVar9 = (int)param_1[2];
      iVar20 = (int)local_108 + iVar9;
      local_108 = CONCAT44(iVar20,(int)local_108);
      if ((char)param_1[0xd] != '\0') {
        local_108 = CONCAT44(iVar9 + iVar20,iVar20);
        iVar20 = iVar9 + iVar20 + iVar9;
      }
      iVar9 = (int)param_1[3];
      iVar15 = (int)param_1[1] * *(int *)((longlong)param_1 + 0xc);
      iVar10 = (int)(((float)iVar15 -
                     ((float)(iVar22 - iVar10) / fVar24) * (float)(int)param_1[1] *
                     (float)*(int *)((longlong)param_1 + 0xc)) + (float)iVar9);
      if (iVar10 <= iVar9) {
        iVar10 = iVar9;
      }
      uStack_100 = CONCAT44(iVar10,iVar9 + iVar15);
      FUN_140050d40(&local_118,*(int *)((longlong)param_1 + 0x14) + iVar20,local_184);
      iVar20 = 0;
      do {
        puVar11 = puStack_110;
        iVar9 = ((int)(((int)param_1[2] >> 0x1f & 7U) + (int)param_1[2]) >> 3) * iVar20 +
                (int)local_108;
        local_1b0 = (longlong **)CONCAT44(local_1b0._4_4_,(int)uStack_100 + (int)param_1[3]);
        local_1b8 = CONCAT44(local_1b8._4_4_,iVar9);
        iVar9 = GdipDrawLineI(*puStack_110,local_a0,iVar9,uStack_100._4_4_ - (int)param_1[3]);
        puVar12 = puStack_110;
        if (iVar9 != 0) {
          *(int *)(puVar11 + 1) = iVar9;
        }
        iVar20 = iVar20 + 1;
      } while (iVar20 < 9);
      lVar3 = (longlong)piStack_b0 - (longlong)local_b8 >> 0x3f;
      if (((longlong)piStack_b0 - (longlong)local_b8) / 0x14 + lVar3 != lVar3) {
        local_1b0 = (longlong **)CONCAT44(local_1b0._4_4_,(int)uStack_100);
        local_1b8 = CONCAT44(local_1b8._4_4_,local_108._4_4_);
        iVar20 = GdipDrawLineI(*puStack_110,local_90,local_108 & 0xffffffff);
        if (iVar20 != 0) {
          *(int *)(puVar12 + 1) = iVar20;
        }
        (**(code **)*param_1)(param_1,&local_118,uStack_100 & 0xffffffff,local_b8[1]);
        piVar19 = piStack_b0;
        if (local_b8 != piStack_b0) {
          piVar16 = local_b8 + 2;
          do {
            iVar9 = piVar16[2];
            iVar10 = piVar16[-2];
            iVar20 = iVar10 + iVar9 / *piVar16;
            if (iVar20 < iVar10 + iVar9) {
              do {
                puVar11 = puStack_110;
                dVar23 = (double)(((float)iVar20 - (float)(int)local_f8) /
                                 ((float)iVar22 - (float)(int)local_f8));
                local_1b0 = (longlong **)
                            CONCAT44(local_1b0._4_4_,
                                     (int)((dVar7 - dVar23) * (double)(int)uStack_100 +
                                          (double)uStack_100._4_4_ * dVar23));
                local_1b8 = CONCAT44(local_1b8._4_4_,local_108._4_4_);
                iVar9 = GdipDrawLineI(*puStack_110,local_a0,local_108 & 0xffffffff);
                if (iVar9 != 0) {
                  *(int *)(puVar11 + 1) = iVar9;
                }
                iVar9 = piVar16[2];
                iVar20 = iVar20 + iVar9 / *piVar16;
                iVar10 = piVar16[-2];
              } while (iVar20 < iVar10 + iVar9);
            }
            puVar11 = puStack_110;
            dVar23 = (double)(((float)(iVar9 + iVar10) - (float)(int)local_f8) /
                             ((float)iVar22 - (float)(int)local_f8));
            iVar9 = (int)((dVar7 - dVar23) * (double)(int)uStack_100 +
                         (double)uStack_100._4_4_ * dVar23);
            local_1b0 = (longlong **)CONCAT44(local_1b0._4_4_,iVar9);
            local_1b8 = CONCAT44(local_1b8._4_4_,local_108._4_4_);
            iVar20 = GdipDrawLineI(*puStack_110,local_90,local_108 & 0xffffffff,iVar9);
            if (iVar20 != 0) {
              *(int *)(puVar11 + 1) = iVar20;
            }
            (**(code **)*param_1)(param_1,&local_118,iVar9,piVar16[-1] + 1);
            piVar1 = piVar16 + 3;
            piVar16 = piVar16 + 5;
          } while (piVar1 != piVar19);
        }
      }
      puVar11 = puStack_110;
      iVar20 = (int)param_1[2];
      local_1b0 = (longlong **)((ulonglong)local_1b0 & 0xffffffff00000000);
      if ((char)param_1[0xd] == '\0') {
        iVar9 = ((int)(iVar20 + (iVar20 >> 0x1f & 7U)) >> 3) - (int)local_108;
        iVar20 = (int)(iVar20 + (iVar20 >> 0x1f & 0xfU)) >> 4;
      }
      else {
        iVar9 = iVar20 * 2 - (int)local_108;
      }
      local_1b8 = CONCAT44(local_1b8._4_4_,
                           (int)uStack_100 + 1 + ((int)param_1[3] * 2 - uStack_100._4_4_));
      iVar20 = GdipSetClipRectI(*puStack_110,(int)local_108 - iVar20,
                                uStack_100._4_4_ - (int)param_1[3],local_108._4_4_ + 1 + iVar9);
      if (iVar20 != 0) {
        *(int *)(puVar11 + 1) = iVar20;
      }
      (**(code **)(*param_1 + 8))(param_1,&local_118);
      puVar11 = puStack_110;
      iVar20 = GdipResetClip(*puStack_110);
      if (iVar20 != 0) {
        *(int *)(puVar11 + 1) = iVar20;
      }
      iVar20 = *(int *)((longlong)param_1 + 0x14) + (int)param_1[2] + (int)local_108;
      if ((char)param_1[0xd] != '\0') {
        iVar20 = (int)param_1[2] + iVar20;
      }
      local_108 = CONCAT44(local_108._4_4_,iVar20);
      uVar17 = (ulonglong)local_198;
      iVar10 = iVar22;
      iVar9 = local_1a8;
      iVar20 = local_194;
      if (local_b8 != piStack_b0) {
        piStack_b0 = local_b8;
      }
    }
    uVar18 = local_190;
    local_180 = CONCAT44(iVar21,iVar22);
    uStack_178 = CONCAT44(iVar9,iVar20);
    iVar15 = (int)uVar17;
    local_170 = CONCAT44(local_170._4_4_,iVar15);
    if (piStack_b0 == local_a8) {
      FUN_140055fa0(&local_b8,piStack_b0,&local_180);
      iVar9 = local_1a8;
    }
    else {
      *piStack_b0 = iVar22;
      piStack_b0[1] = iVar21;
      piStack_b0[2] = iVar20;
      piStack_b0[3] = iVar9;
      piStack_b0[4] = iVar15;
      piStack_b0 = piStack_b0 + 5;
    }
    iVar21 = iVar21 + 1;
    iVar22 = iVar22 + iVar15;
    iVar15 = (int)local_120;
    if ((char)uVar18 != '\0') {
      if (local_b8 != (int *)0x0) {
        uVar17 = (((longlong)local_a8 - (longlong)local_b8) / 0x14) * 0x14;
        piVar19 = local_b8;
        if (0xfff < uVar17) {
          piVar19 = *(int **)(local_b8 + -2);
          if (0x1f < (ulonglong)((longlong)local_b8 + (-8 - (longlong)piVar19))) {
                    /* WARNING: Subroutine does not return */
            FUN_1402a2d34((longlong)local_a8 - (longlong)local_b8,uVar17 + 0x27);
          }
        }
        FUN_140004c40(piVar19);
      }
      puVar12 = (undefined8 *)FUN_1400f3188(0x28);
      puVar11 = (undefined8 *)0x0;
      if (puVar12 == (undefined8 *)0x0) {
        local_80 = (longlong *)0x0;
        puVar12 = puVar11;
      }
      else {
        *puVar12 = 0;
        puVar12[1] = 0;
        *(undefined4 *)(puVar12 + 1) = 1;
        *(undefined4 *)((longlong)puVar12 + 0xc) = 1;
        *puVar12 = std::_Ref_count_obj2<Gdiplus::Bitmap>::vftable;
        puVar12[2] = Gdiplus::Bitmap::vftable;
        local_80 = (longlong *)0x0;
        local_1b0 = &local_80;
        local_1b8 = 0;
        uVar8 = GdipCreateBitmapFromScan0(uStack_c0 & 0xffffffff,uStack_c0._4_4_,0,0x26200a);
        *(undefined4 *)(puVar12 + 4) = uVar8;
        puVar12[3] = local_80;
      }
      puVar14 = (undefined8 *)FUN_140056300(puVar12 + 2);
      if (local_c8 != (undefined8 *)0x0) {
        puVar11 = (undefined8 *)local_c8[1];
      }
      iVar22 = GdipDrawImageI(*puVar14,puVar11,0,0);
      if (iVar22 != 0) {
        *(int *)(puVar14 + 1) = iVar22;
      }
      if (puVar14 != (undefined8 *)0x0) {
        GdipDeleteGraphics(*puVar14);
        GdipFree(puVar14);
      }
      param_1[7] = (longlong)(puVar12 + 2);
      plVar5 = (longlong *)param_1[8];
      param_1[8] = (longlong)puVar12;
      if (plVar5 != (longlong *)0x0) {
        LOCK();
        plVar2 = plVar5 + 1;
        lVar3 = *plVar2;
        *(int *)plVar2 = (int)*plVar2 + -1;
        UNLOCK();
        if ((int)lVar3 == 1) {
          (**(code **)*plVar5)(plVar5);
          LOCK();
          piVar19 = (int *)((longlong)plVar5 + 0xc);
          iVar22 = *piVar19;
          *piVar19 = *piVar19 + -1;
          UNLOCK();
          if (iVar22 == 1) {
            (**(code **)(*plVar5 + 8))(plVar5);
          }
        }
      }
      plVar5 = local_150;
      *local_150 = 0;
      local_150[1] = 0;
      if (param_1[8] != 0) {
        LOCK();
        piVar19 = (int *)(param_1[8] + 8);
        *piVar19 = *piVar19 + 1;
        UNLOCK();
      }
      *local_150 = param_1[7];
      local_150[1] = param_1[8];
      GdipDeletePen(local_a0);
      GdipDeletePen(local_90);
      local_118 = ChuniChartBitmapExporterContext::vftable;
      if (local_c8 != (undefined8 *)0x0) {
        (**(code **)*local_c8)(local_c8,1);
      }
      if (puStack_d0 != (undefined8 *)0x0) {
        (**(code **)*puStack_d0)(puStack_d0,1);
      }
      if (local_d8 != (undefined8 *)0x0) {
        (**(code **)*local_d8)(local_d8,1);
      }
      if (puStack_e0 != (undefined8 *)0x0) {
        (**(code **)*puStack_e0)(puStack_e0,1);
      }
      puVar11 = puStack_110;
      if (puStack_110 != (undefined8 *)0x0) {
        GdipDeleteGraphics(*puStack_110);
        GdipFree(puVar11);
      }
      return plVar5;
    }
  } while( true );
}


=== FUN_140054fb0 140054fb0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 * FUN_140054fb0(longlong param_1,undefined8 *param_2,byte param_3)

{
  int *piVar1;
  longlong *plVar2;
  longlong lVar3;
  longlong *plVar4;
  int iVar5;
  undefined4 uVar6;
  int iVar7;
  int iVar8;
  undefined8 *puVar9;
  ulonglong uVar10;
  undefined8 uVar11;
  longlong *plVar12;
  uint uVar13;
  ulonglong uVar14;
  undefined8 ******ppppppuVar15;
  undefined8 uVar16;
  ulonglong uVar17;
  undefined1 auStack_218 [32];
  longlong *local_1f8;
  undefined8 *local_1f0;
  undefined8 *local_1e8;
  undefined8 local_1e0;
  undefined8 local_1d8;
  byte local_1c8;
  char local_1c7;
  undefined8 ******local_1c0;
  longlong lStack_1b8;
  undefined8 local_1b0;
  undefined8 uStack_1a8;
  undefined1 local_198 [32];
  ulonglong local_178;
  ulonglong local_170;
  longlong local_168;
  undefined8 local_160;
  undefined8 local_158;
  int iStack_150;
  undefined4 uStack_14c;
  longlong local_148;
  undefined8 uStack_140;
  undefined8 local_138;
  undefined8 uStack_130;
  undefined8 local_128;
  undefined8 uStack_120;
  undefined **local_118;
  ulonglong uStack_110;
  undefined8 local_108;
  undefined8 local_100;
  undefined8 uStack_f8;
  undefined8 local_f0;
  undefined8 uStack_e8;
  undefined8 local_e0;
  undefined8 local_d8;
  undefined8 local_d0;
  undefined8 uStack_c8;
  longlong local_c0;
  longlong *plStack_b8;
  undefined8 ******local_b0;
  longlong lStack_a8;
  undefined4 local_a0;
  undefined4 uStack_9c;
  undefined4 uStack_98;
  undefined4 uStack_94;
  undefined8 local_90;
  undefined8 uStack_88;
  undefined **local_80;
  ulonglong uStack_78;
  undefined8 local_70;
  undefined **local_68;
  longlong lStack_60;
  undefined8 local_58;
  ulonglong local_50;
  
  local_50 = DAT_1403f19c0 ^ (ulonglong)auStack_218;
  if (*(longlong *)(param_1 + 0x38) == 0) {
    *param_2 = 0;
    param_2[1] = 0;
    return param_2;
  }
  local_1c7 = '\0';
  if (*(longlong *)(param_1 + 0x40) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(param_1 + 0x40) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  lVar3 = *(longlong *)(param_1 + 0x38);
  plVar4 = *(longlong **)(param_1 + 0x40);
  local_1c8 = param_3;
  local_168 = lVar3;
  local_148 = param_1;
  local_138 = param_2;
  local_c0 = lVar3;
  plStack_b8 = plVar4;
  if (param_3 != 0) {
    local_178 = local_178 & 0xffffffff00000000;
    iVar5 = GdipGetImageHeight(*(undefined8 *)(lVar3 + 8),&local_178);
    if (iVar5 != 0) {
      *(int *)(lVar3 + 0x10) = iVar5;
    }
    local_170 = CONCAT44(local_170._4_4_,(int)local_178 + (uint)local_1c8 * 0x80);
    local_178 = local_178 & 0xffffffff00000000;
    iVar5 = GdipGetImageWidth(*(undefined8 *)(lVar3 + 8),&local_178);
    if (iVar5 != 0) {
      *(int *)(lVar3 + 0x10) = iVar5;
    }
    puVar9 = (undefined8 *)FUN_1400f3188(0x28);
    local_138 = puVar9;
    if (puVar9 == (undefined8 *)0x0) {
      puVar9 = (undefined8 *)0x0;
    }
    else {
      *puVar9 = 0;
      puVar9[1] = 0;
      *(undefined4 *)(puVar9 + 1) = 1;
      *(undefined4 *)((longlong)puVar9 + 0xc) = 1;
      *puVar9 = std::_Ref_count_obj2<Gdiplus::Bitmap>::vftable;
      puVar9[2] = Gdiplus::Bitmap::vftable;
      local_160 = 0;
      local_1f0 = &local_160;
      local_1f8 = (longlong *)0x0;
      uVar6 = GdipCreateBitmapFromScan0(local_178 & 0xffffffff,local_170 & 0xffffffff,0,0x26200a);
      *(undefined4 *)(puVar9 + 4) = uVar6;
      puVar9[3] = local_160;
    }
    local_158 = puVar9 + 2;
    iStack_150 = (int)puVar9;
    uStack_14c = (undefined4)((ulonglong)puVar9 >> 0x20);
    FUN_140004910(param_1 + 0x38,&local_158);
    plVar12 = (longlong *)CONCAT44(uStack_14c,iStack_150);
    if (plVar12 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar12 + 1;
      lVar3 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar3 == 1) {
        (**(code **)*plVar12)(plVar12);
        LOCK();
        piVar1 = (int *)((longlong)plVar12 + 0xc);
        iVar5 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar5 == 1) {
          (**(code **)(*plVar12 + 8))(plVar12);
        }
      }
    }
    local_1c7 = '\x01';
  }
  lVar3 = local_168;
  local_158._0_4_ = 0.0;
  local_158._4_4_ = 0;
  iStack_150 = 0;
  uStack_14c = 0;
  local_160 = 0;
  if (*(longlong *)(param_1 + 0x38) != 0) {
    iStack_150 = GdipGetImageGraphicsContext
                           (*(undefined8 *)(*(longlong *)(param_1 + 0x38) + 8),&local_160);
  }
  iVar5 = iStack_150;
  uVar16 = local_160;
  local_158._0_4_ = (float)local_160;
  local_158._4_4_ = (undefined4)((ulonglong)local_160 >> 0x20);
  if (local_1c7 != '\0') {
    iVar7 = GdipGraphicsClear(local_160,0xff000000);
    if (iVar7 != 0) {
      iVar5 = iVar7;
    }
    if (lVar3 == 0) {
      uVar11 = 0;
    }
    else {
      uVar11 = *(undefined8 *)(lVar3 + 8);
    }
    iVar7 = GdipDrawImageI(uVar16,uVar11,0,(ulonglong)local_1c8 << 7);
    iStack_150 = iVar5;
    if (iVar7 != 0) {
      iStack_150 = iVar7;
    }
  }
  iVar5 = iStack_150;
  uStack_78 = 0;
  local_70 = 0;
  local_80 = Gdiplus::SolidBrush::vftable;
  local_170 = 0;
  uVar6 = GdipCreateSolidFill(0xffffffff,&local_170);
  uVar17 = local_170;
  local_70 = CONCAT44(local_70._4_4_,uVar6);
  uStack_78 = local_170;
  lStack_60 = 0;
  local_58 = 0;
  local_68 = Gdiplus::SolidBrush::vftable;
  local_168 = 0;
  uVar6 = GdipCreateSolidFill(0xff000000,&local_168);
  local_58 = CONCAT44(local_58._4_4_,uVar6);
  lStack_60 = local_168;
  local_100 = 0;
  uStack_f8 = 0;
  FUN_1400561c0(&local_100);
  local_90 = 0;
  uStack_88 = 0;
  FUN_1400561c0(&local_90);
  local_d0 = 0;
  uStack_c8 = 0;
  FUN_1400561c0(&local_d0);
  if (local_1c8 == 0) goto LAB_1400557ef;
  local_f0 = 0;
  uStack_e8 = 0;
  local_e0 = 0;
  local_d8 = 0;
  FUN_140003b50(&local_f0,&DAT_1403511c8,3);
  FUN_1400034a0(&local_b0,*(longlong *)(param_1 + 0x28) + 0xb8);
  uStack_110 = 0;
  local_108 = 0;
  local_118 = Gdiplus::SolidBrush::vftable;
  local_178 = 0;
  uVar6 = GdipCreateSolidFill(0xffffffff,&local_178);
  uVar17 = local_178;
  local_108 = CONCAT44(local_108._4_4_,uVar6);
  uStack_110 = local_178;
  switch(*(undefined4 *)(*(longlong *)(param_1 + 0x28) + 0xb0)) {
  case 0:
    FUN_14000cf80(&local_f0,L"BASIC",5);
    uVar11 = 0xff00cc00;
    break;
  case 1:
    FUN_14000cf80(&local_f0,L"ADVANCED",8);
    uVar11 = 0xffffcc00;
    break;
  case 2:
    FUN_14000cf80(&local_f0,L"EXPERT",6);
    uVar11 = 0xffff6666;
    break;
  case 3:
    FUN_14000cf80(&local_f0,L"MASTER",6);
    uVar11 = 0xffe580ff;
    break;
  case 4:
    FUN_14000cf80(&local_f0,L"WORLD\'S END",0xb);
    puVar9 = (undefined8 *)(*(longlong *)(param_1 + 0x28) + 0xb8);
    if (7 < *(ulonglong *)(*(longlong *)(param_1 + 0x28) + 0xd0)) {
      puVar9 = (undefined8 *)*puVar9;
    }
    iVar7 = FUN_1402a8c84(puVar9);
    uVar17 = (ulonglong)iVar7;
    local_1c0 = (undefined8 ******)0x0;
    lStack_1b8 = 0;
    if (0x7ffffffffffffffe < uVar17) {
                    /* WARNING: Subroutine does not return */
      FUN_140002600();
    }
    local_1b0 = uVar17;
    if (uVar17 < 8) {
      uStack_1a8 = 7;
      if (iVar7 != 0) {
        ppppppuVar15 = &local_1c0;
        for (uVar14 = uVar17; uVar14 != 0; uVar14 = uVar14 - 1) {
          *(undefined2 *)ppppppuVar15 = 0x2605;
          ppppppuVar15 = (undefined8 ******)((longlong)ppppppuVar15 + 2);
        }
      }
      *(undefined2 *)(local_198 + uVar17 * 2 + -0x28) = 0;
    }
    else {
      uVar10 = uVar17 | 7;
      uVar14 = 0x7ffffffffffffffe;
      if ((uVar10 < 0x7fffffffffffffff) && (uVar14 = uVar10, uVar10 < 10)) {
        uVar14 = 10;
      }
      local_138 = (undefined8 *)(uVar14 + 1);
      local_1c0 = (undefined8 ******)FUN_140002760(&local_1c0,&local_138);
      ppppppuVar15 = local_1c0;
      for (uVar10 = uVar17; uVar10 != 0; uVar10 = uVar10 - 1) {
        *(undefined2 *)ppppppuVar15 = 0x2605;
        ppppppuVar15 = (undefined8 ******)((longlong)ppppppuVar15 + 2);
      }
      *(undefined2 *)((longlong)local_1c0 + uVar17 * 2) = 0;
      uStack_1a8 = uVar14;
    }
    if (7 < CONCAT44(uStack_94,uStack_98)) {
      lVar3 = CONCAT44(uStack_94,uStack_98) * 2;
      if (0xfff < lVar3 + 2U) {
        if (0x1f < (ulonglong)((longlong)local_b0 + (-8 - (longlong)local_b0[-1]))) {
                    /* WARNING: Subroutine does not return */
          FUN_1402a2d34(local_b0[-1],lVar3 + 0x29);
        }
      }
      FUN_140004c40();
    }
    local_b0 = local_1c0;
    lStack_a8 = lStack_1b8;
    local_a0 = (undefined4)local_1b0;
    uStack_9c = local_1b0._4_4_;
    uStack_98 = (undefined4)uStack_1a8;
    uStack_94 = uStack_1a8._4_4_;
    local_1b0 = 0;
    uStack_1a8 = 7;
    local_1c0 = (undefined8 ******)((ulonglong)local_1c0 & 0xffffffffffff0000);
    FUN_140002a40(&local_1c0);
    uVar17 = local_178;
    iVar8 = GdipSetSolidFillColor(local_178,0xffddddff);
    iVar7 = (int)local_108;
    if (iVar8 != 0) {
      iVar7 = iVar8;
    }
    local_108 = CONCAT44(local_108._4_4_,iVar7);
    param_1 = local_148;
    goto switchD_14005535f_default;
  case 5:
    FUN_14000cf80(&local_f0,L"ULTIMA",6);
    uVar11 = 0xffff80bf;
    break;
  default:
    goto switchD_14005535f_default;
  }
  iVar7 = GdipSetSolidFillColor(uVar17,uVar11);
  if (iVar7 != 0) {
    local_108 = CONCAT44(local_108._4_4_,iVar7);
  }
switchD_14005535f_default:
  uVar11 = FUN_1400344a0(local_198,&DAT_1403511dc,&local_f0);
  puVar9 = (undefined8 *)FUN_140008910(uVar11,L" Lv.",4);
  local_138 = (undefined8 *)*puVar9;
  uStack_130 = puVar9[1];
  local_128 = puVar9[2];
  uStack_120 = puVar9[3];
  puVar9[2] = 0;
  puVar9[3] = 7;
  *(undefined2 *)puVar9 = 0;
  ppppppuVar15 = &local_b0;
  if (7 < CONCAT44(uStack_94,uStack_98)) {
    ppppppuVar15 = local_b0;
  }
  plVar12 = (longlong *)FUN_140008910(&local_138,ppppppuVar15,CONCAT44(uStack_9c,local_a0));
  local_1c0 = (undefined8 ******)*plVar12;
  lStack_1b8 = plVar12[1];
  local_1b0 = plVar12[2];
  uStack_1a8 = plVar12[3];
  plVar12[2] = 0;
  plVar12[3] = 7;
  *(undefined2 *)plVar12 = 0;
  ppppppuVar15 = &local_1c0;
  if (7 < uStack_1a8) {
    ppppppuVar15 = local_1c0;
  }
  local_148 = _DAT_140398880;
  uStack_140 = _UNK_140398888;
  local_1f0 = (undefined8 *)0x0;
  local_1f8 = &local_148;
  local_1e8 = (undefined8 *)uVar17;
  iVar7 = GdipDrawString(uVar16,ppppppuVar15,0xffffffff,local_90);
  if (iVar7 != 0) {
    iVar5 = iVar7;
  }
  iStack_150 = iVar5;
  FUN_140002a40(&local_1c0);
  FUN_140002a40(&local_138);
  FUN_140002a40(local_198);
  puVar9 = (undefined8 *)FUN_1400344a0(local_198,L"TITLE: ",*(longlong *)(param_1 + 0x28) + 0x10);
  if (7 < (ulonglong)puVar9[3]) {
    puVar9 = (undefined8 *)*puVar9;
  }
  local_148 = _DAT_140398890;
  uStack_140 = _UNK_140398898;
  local_1e8 = (undefined8 *)local_170;
  local_1f0 = (undefined8 *)0x0;
  local_1f8 = &local_148;
  iVar7 = GdipDrawString(uVar16,puVar9,0xffffffff,local_100);
  if (iVar7 != 0) {
    iVar5 = iVar7;
  }
  iStack_150 = iVar5;
  FUN_140002a40(local_198);
  puVar9 = (undefined8 *)FUN_1400344a0(local_198,L"ARTIST: ",*(longlong *)(param_1 + 0x28) + 0x50);
  if (7 < (ulonglong)puVar9[3]) {
    puVar9 = (undefined8 *)*puVar9;
  }
  local_148 = _DAT_1403988a0;
  uStack_140 = _UNK_1403988a8;
  local_1e8 = (undefined8 *)local_170;
  local_1f0 = (undefined8 *)0x0;
  local_1f8 = &local_148;
  iVar7 = GdipDrawString(uVar16,puVar9,0xffffffff,local_100);
  iStack_150 = iVar5;
  if (iVar7 != 0) {
    iStack_150 = iVar7;
  }
  FUN_140002a40(local_198);
  puVar9 = (undefined8 *)FUN_1400344a0(local_198,L"DESIGNER: ",*(longlong *)(param_1 + 0x28) + 0x90)
  ;
  if (7 < (ulonglong)puVar9[3]) {
    puVar9 = (undefined8 *)*puVar9;
  }
  local_c0 = _DAT_1403988b0;
  plStack_b8 = _UNK_1403988b8;
  local_1e8 = (undefined8 *)local_170;
  local_1f0 = (undefined8 *)0x0;
  local_1f8 = &local_c0;
  GdipDrawString(uVar16,puVar9,0xffffffff,local_100);
  FUN_140002a40(local_198);
  GdipDeleteBrush(uVar17);
  FUN_140002a40(&local_b0);
  FUN_140002a40(&local_f0);
  uVar17 = local_170;
LAB_1400557ef:
  uStack_140 = 0;
  local_148 = 0;
  iVar5 = GdipCreateStringFormat(0,0,&local_148);
  uStack_130 = 0;
  local_138 = (undefined8 *)0x0;
  lVar3 = *(longlong *)(param_1 + 0x38);
  local_178 = local_178 & 0xffffffff00000000;
  uStack_140._0_4_ = iVar5;
  iVar5 = GdipGetImageWidth(*(undefined8 *)(lVar3 + 8),&local_178);
  if (iVar5 != 0) {
    *(int *)(lVar3 + 0x10) = iVar5;
  }
  uVar13 = (int)local_178 - 2;
  iVar5 = GdipSetStringFormatAlign(local_148,2);
  if (iVar5 != 0) {
    uStack_140._0_4_ = iVar5;
  }
  local_158._4_4_ = 0x40000000;
  iStack_150 = 0;
  uStack_14c = 0;
  local_1d8 = 0;
  local_1e0 = 0;
  local_1e8 = &local_138;
  local_1f0 = (undefined8 *)local_148;
  local_1f8 = &local_158;
  local_158._0_4_ = (float)uVar13;
  GdipMeasureString(uVar16,L"Generated by Margrete",0xffffffff,local_d0);
  local_1f0 = (undefined8 *)CONCAT44(local_1f0._4_4_,uStack_130._4_4_);
  local_1f8 = (longlong *)CONCAT44(local_1f8._4_4_,(undefined4)uStack_130);
  GdipFillRectangle(uVar16,local_168,(undefined4)local_138,local_138._4_4_);
  local_158._4_4_ = 0x40000000;
  iStack_150 = 0;
  uStack_14c = 0;
  local_1f0 = (undefined8 *)local_148;
  local_1f8 = &local_158;
  local_1e8 = (undefined8 *)uVar17;
  local_158._0_4_ = (float)uVar13;
  GdipDrawString(uVar16,L"Generated by Margrete",0xffffffff,local_d0);
  GdipDeleteStringFormat(local_148);
  *param_2 = 0;
  param_2[1] = 0;
  if (*(longlong *)(param_1 + 0x40) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(param_1 + 0x40) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
    uVar16 = local_160;
    uVar17 = local_170;
  }
  *param_2 = *(undefined8 *)(param_1 + 0x38);
  param_2[1] = *(undefined8 *)(param_1 + 0x40);
  GdipDeleteFont(local_d0);
  GdipDeleteFont(local_90);
  GdipDeleteFont(local_100);
  GdipDeleteBrush(local_168);
  GdipDeleteBrush(uVar17);
  GdipDeleteGraphics(uVar16);
  if (plVar4 != (longlong *)0x0) {
    LOCK();
    plVar12 = plVar4 + 1;
    lVar3 = *plVar12;
    *(int *)plVar12 = (int)*plVar12 + -1;
    UNLOCK();
    if ((int)lVar3 == 1) {
      (**(code **)*plVar4)(plVar4);
      LOCK();
      piVar1 = (int *)((longlong)plVar4 + 0xc);
      iVar5 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar5 == 1) {
        (**(code **)(*plVar4 + 8))(plVar4);
      }
    }
  }
  return param_2;
}


=== FUN_140050b00 140050b00

undefined8 FUN_140050b00(undefined8 param_1,ulonglong param_2)

{
  FUN_140050b40();
  if ((param_2 & 1) != 0) {
    FUN_140004c40(param_1,0x60);
  }
  return param_1;
}


=== FUN_140050bd0 140050bd0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 * FUN_140050bd0(longlong param_1,undefined8 *param_2)

{
  undefined4 uVar1;
  undefined4 uVar2;
  int iVar3;
  undefined8 *puVar4;
  undefined8 *puVar5;
  undefined8 uVar6;
  undefined1 auStack_68 [32];
  undefined8 local_48;
  undefined8 **local_40;
  undefined8 *local_30;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  *param_2 = 0;
  param_2[1] = 0;
  uVar6 = 0;
  local_30 = param_2;
  puVar4 = (undefined8 *)FUN_1400f3188(0x28);
  if (puVar4 == (undefined8 *)0x0) {
    puVar4 = (undefined8 *)0x0;
    local_30 = (undefined8 *)0x0;
  }
  else {
    local_30 = (undefined8 *)0x0;
    *puVar4 = 0;
    puVar4[1] = 0;
    *(undefined4 *)(puVar4 + 1) = 1;
    *(undefined4 *)((longlong)puVar4 + 0xc) = 1;
    *puVar4 = std::_Ref_count_obj2<Gdiplus::Bitmap>::vftable;
    uVar2 = *(undefined4 *)(param_1 + 0x5c);
    uVar1 = *(undefined4 *)(param_1 + 0x58);
    puVar4[2] = Gdiplus::Bitmap::vftable;
    local_40 = &local_30;
    local_48 = 0;
    uVar2 = GdipCreateBitmapFromScan0(uVar1,uVar2,0,0x26200a);
    *(undefined4 *)(puVar4 + 4) = uVar2;
    puVar4[3] = local_30;
  }
  *param_2 = 0;
  param_2[1] = 0;
  *param_2 = puVar4 + 2;
  param_2[1] = puVar4;
  puVar5 = (undefined8 *)GdipAlloc(0x10);
  if (puVar5 == (undefined8 *)0x0) {
    puVar5 = (undefined8 *)0x0;
  }
  else {
    *puVar5 = 0;
    puVar5[1] = 0;
    local_30 = (undefined8 *)0x0;
    if (puVar4 + 2 != (undefined8 *)0x0) {
      uVar2 = GdipGetImageGraphicsContext(puVar4[3],&local_30);
      *(undefined4 *)(puVar5 + 1) = uVar2;
    }
    *puVar5 = local_30;
  }
  if (*(longlong *)(param_1 + 0x50) != 0) {
    uVar6 = *(undefined8 *)(*(longlong *)(param_1 + 0x50) + 8);
  }
  iVar3 = GdipDrawImageI(*puVar5,uVar6,0,0);
  if (iVar3 != 0) {
    *(int *)(puVar5 + 1) = iVar3;
  }
  if (puVar5 != (undefined8 *)0x0) {
    GdipDeleteGraphics(*puVar5);
    GdipFree(puVar5);
  }
  return param_2;
}


=== FUN_140050d40 140050d40

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_140050d40(longlong param_1,uint param_2,uint param_3)

{
  int iVar1;
  undefined4 uVar2;
  undefined8 *puVar3;
  longlong lVar4;
  ulonglong *puVar5;
  float fVar6;
  float fVar7;
  undefined1 auStack_58 [32];
  ulonglong local_38;
  ulonglong local_30;
  
  local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_58;
  lVar4 = *(longlong *)(param_1 + 0x50);
  if (lVar4 != 0) {
    local_38 = local_38 & 0xffffffff00000000;
    iVar1 = GdipGetImageWidth(*(undefined8 *)(lVar4 + 8),&local_38);
    if (iVar1 != 0) {
      *(int *)(lVar4 + 0x10) = iVar1;
    }
    if (param_2 <= (uint)local_38) {
      lVar4 = *(longlong *)(param_1 + 0x50);
      local_38 = local_38 & 0xffffffff00000000;
      iVar1 = GdipGetImageHeight(*(undefined8 *)(lVar4 + 8),&local_38);
      if (iVar1 != 0) {
        *(int *)(lVar4 + 0x10) = iVar1;
      }
      if (param_3 <= (uint)local_38) goto LAB_140050ef3;
    }
  }
  puVar3 = (undefined8 *)GdipAlloc(0x18);
  if (puVar3 == (undefined8 *)0x0) {
    lVar4 = 0;
  }
  else {
    *puVar3 = 0;
    puVar3[1] = 0;
    puVar3[2] = 0;
    fVar6 = ceilf((float)param_3 * _DAT_1403985d8);
    fVar6 = fVar6 * _DAT_1403987e4;
    fVar7 = ceilf((float)param_2 * _DAT_1403985d8);
    lVar4 = FUN_140004ac0(puVar3,(int)(fVar7 * _DAT_1403987e4),(int)fVar6,0x26200a);
  }
  puVar5 = (ulonglong *)GdipAlloc(0x10);
  if (puVar5 == (ulonglong *)0x0) {
    puVar5 = (ulonglong *)0x0;
  }
  else {
    local_38 = 0;
    *puVar5 = 0;
    puVar5[1] = 0;
    if (lVar4 != 0) {
      uVar2 = GdipGetImageGraphicsContext(*(undefined8 *)(lVar4 + 8),&local_38);
      *(undefined4 *)(puVar5 + 1) = uVar2;
    }
    *puVar5 = local_38;
  }
  puVar3 = *(undefined8 **)(param_1 + 8);
  *(ulonglong **)(param_1 + 8) = puVar5;
  if (puVar3 != (undefined8 *)0x0) {
    GdipDeleteGraphics(*puVar3);
    GdipFree(puVar3);
  }
  puVar3 = *(undefined8 **)(param_1 + 8);
  iVar1 = GdipGraphicsClear(*puVar3,0xff000000);
  if (iVar1 != 0) {
    *(int *)(puVar3 + 1) = iVar1;
  }
  if (*(longlong *)(param_1 + 0x50) != 0) {
    puVar3 = *(undefined8 **)(param_1 + 8);
    iVar1 = GdipDrawImageI(*puVar3,*(undefined8 *)(*(longlong *)(param_1 + 0x50) + 8),0,0);
    if (iVar1 != 0) {
      *(int *)(puVar3 + 1) = iVar1;
    }
  }
  puVar3 = *(undefined8 **)(param_1 + 0x50);
  *(longlong *)(param_1 + 0x50) = lVar4;
  if (puVar3 != (undefined8 *)0x0) {
    (**(code **)*puVar3)(puVar3,1);
  }
LAB_140050ef3:
  *(uint *)(param_1 + 0x58) = param_2;
  *(uint *)(param_1 + 0x5c) = param_3;
  return;
}


